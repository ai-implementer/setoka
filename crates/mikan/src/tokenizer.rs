//! vaporetto による日本語分かち書き＋正規化。
//!
//! ⚠️ index 時と query 時の整合の要。このパイプラインの**順序を入れ替えないこと**:
//! 1. `KyteaFullwidthFilter` で半角→全角（BCCWJ モデルは全角文字で学習されているため、
//!    NFKC を先にかけるとモデル入力が半角化して分割精度が落ちる）
//! 2. vaporetto で分割
//! 3. token ごとに NFKC 正規化（全角英数→半角に戻る）→ 小文字化
//! 4. 英数・文字を 1 つも含まない token（記号のみ）を除外

use unicode_normalization::UnicodeNormalization;
use vaporetto::{Model, Predictor, Sentence};
use vaporetto_rules::StringFilter;
use vaporetto_rules::string_filters::KyteaFullwidthFilter;

use crate::error::FormatError;

pub struct Tokenizer {
    predictor: Predictor,
    fullwidth: KyteaFullwidthFilter,
}

/// vaporetto 0.6 以前（bincode）のモデルの先頭の印。0.7 からは `VaporettoTokenizer 0.7.0\n`（postcard）で、
/// vaporetto は印が違うと「model version mismatch」とだけ返すので、旧形式はここで見分ける（v0.23 Phase 114）
const LEGACY_MODEL_MAGIC: &[u8] = b"VaporettoTokenizer 0.5.0\n";

/// 今の vaporetto（0.7）が読むモデルの先頭の印（vaporetto の `MODEL_MAGIC` と同じ。vaporetto は公開していないので写す）。
/// [`Tokenizer::check_zstd_model_bytes`] はこれと照合する（旧形式だけを拒むと、ほかの読めないモデルを通して
/// しまう。PR #144 のレビュー指摘）。長さは [`LEGACY_MODEL_MAGIC`] と同じ
const MODEL_MAGIC: &[u8] = b"VaporettoTokenizer 0.7.0\n";

impl Tokenizer {
    /// zstd 圧縮モデル（`.model.zst` のバイト列）から構築する。
    /// 伸長は純 Rust の ruzstd（wasm でも同じコードが動く）。vaporetto 0.6 以前の形式のモデルは
    /// [`FormatError::LegacyModel`] を返す
    pub fn from_zstd_model_bytes(bytes: &[u8]) -> Result<Self, FormatError> {
        let (head, decoder) = open_model(bytes)?;
        let model = Model::read(std::io::Read::chain(head.as_slice(), decoder))
            .map_err(|e| FormatError::Model(format!("モデルのパースに失敗: {e}")))?;
        // 第 2 引数 = タグ予測（品詞等）。検索には不要なので無効
        let predictor = Predictor::new(model, false)
            .map_err(|e| FormatError::Model(format!("Predictor の構築に失敗: {e}")))?;
        Ok(Self {
            predictor,
            fullwidth: KyteaFullwidthFilter,
        })
    }

    /// モデルの形式だけを確かめる（先頭を伸長して印を見る。モデル全体は読まない）。今の形式（vaporetto 0.7）の
    /// 印でなければエラーで、vaporetto 0.6 以前の形式なら [`FormatError::LegacyModel`]、ほかは
    /// [`FormatError::Model`]。トークナイザを作らずに済む呼び出し側（索引のキャッシュがすべて当たったとき・
    /// 索引するページが無いとき）でも、渡されたモデルが読めない形式だと先に気付けるようにする
    pub fn check_zstd_model_bytes(bytes: &[u8]) -> Result<(), FormatError> {
        open_model(bytes).map(|_| ())
    }

    /// 正規化込みの分かち書き。index 側・query 側の両方が**これだけ**を使う
    pub fn tokenize(&self, text: &str) -> Vec<String> {
        let mut tokens = Vec::new();
        // vaporetto の Sentence は改行を含められないため行単位で処理
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let fullwidth = self.fullwidth.filter(line);
            let Ok(mut sentence) = Sentence::from_raw(fullwidth) else {
                continue;
            };
            self.predictor.predict(&mut sentence);
            for token in sentence.iter_tokens() {
                let normalized: String = token.surface().nfkc().collect::<String>().to_lowercase();
                let normalized = normalized.trim().to_string();
                // 記号・空白のみの token は索引に入れない
                if normalized.chars().any(|c| c.is_alphanumeric()) {
                    tokens.push(normalized);
                }
            }
        }
        tokens
    }
}

/// モデルの zstd の伸長（[`open_model`] が先頭を読んだ残り）
type ModelDecoder<'a> =
    ruzstd::decoding::StreamingDecoder<&'a [u8], ruzstd::decoding::FrameDecoder>;

/// zstd を伸長し、先頭の印を読んで照合する。今の形式の印（[`MODEL_MAGIC`]）なら先頭と残りの伸長を返し
/// （つなげばモデル全体を読める）、旧形式の印なら [`FormatError::LegacyModel`]、それ以外は [`FormatError::Model`]
fn open_model(bytes: &[u8]) -> Result<(Vec<u8>, ModelDecoder<'_>), FormatError> {
    let mut decoder = ruzstd::decoding::StreamingDecoder::new(bytes)
        .map_err(|e| FormatError::Model(format!("zstd 伸長に失敗: {e}")))?;
    let mut head = vec![0; MODEL_MAGIC.len()];
    std::io::Read::read_exact(&mut decoder, &mut head)
        .map_err(|e| FormatError::Model(format!("zstd 伸長に失敗: {e}")))?;
    match head.as_slice() {
        h if h == MODEL_MAGIC => Ok((head, decoder)),
        h if h == LEGACY_MODEL_MAGIC => Err(FormatError::LegacyModel),
        _ => Err(FormatError::Model(
            "vaporetto のモデルではないか、対応していない版の形式です（先頭の印が違います）"
                .to_string(),
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::Tokenizer;

    fn tokenizer() -> Tokenizer {
        // テストは同梱モデルを直接読む（feature 不要）
        let bytes = include_bytes!("../assets/model/bccwj-suw_c1.0.model.zst");
        Tokenizer::from_zstd_model_bytes(bytes).unwrap()
    }

    /// `data` をそのまま入れた zstd のフレーム（圧縮しない raw ブロック 1 つ）。旧形式のモデルの
    /// ファイルを同梱せずに、先頭の印だけを持つモデルを作る
    fn zstd_raw(data: &[u8]) -> Vec<u8> {
        // マジック・フレームヘッダ（チェックサムなし・窓 1KB）・最後の raw ブロックのヘッダ（3 バイト）
        let mut out = vec![0x28, 0xB5, 0x2F, 0xFD, 0x00, 0x00];
        let header = (u32::try_from(data.len()).unwrap() << 3) | 1;
        out.extend_from_slice(&header.to_le_bytes()[..3]);
        out.extend_from_slice(data);
        out
    }

    /// vaporetto 0.6 以前の形式のモデルは、vaporetto の「model version mismatch」ではなく
    /// `LegacyModel` で知らせる（v0.23 Phase 114。`search.dictionary` の利用者に変換の手順を案内するため）
    #[test]
    fn 旧形式のモデルは_legacy_model_を返す() {
        let legacy = zstd_raw(b"VaporettoTokenizer 0.5.0\n\x00\x01\x02");
        assert!(matches!(
            Tokenizer::check_zstd_model_bytes(&legacy),
            Err(crate::FormatError::LegacyModel)
        ));
        assert!(matches!(
            Tokenizer::from_zstd_model_bytes(&legacy),
            Err(crate::FormatError::LegacyModel)
        ));
        // 同梱のモデル（0.7 の形式）は通る
        let bundled = include_bytes!("../assets/model/bccwj-suw_c1.0.model.zst");
        assert!(Tokenizer::check_zstd_model_bytes(bundled).is_ok());
        // 印の違うほかのモデルは Model のエラー。形式だけの確認でも通さない（旧形式だけを拒んでいたので、索引する
        // ページが無いと読めないモデルを dist へ写していた。PR #144 のレビュー指摘）
        for other in [
            zstd_raw(b"VaporettoTokenizer 0.4.0\n\x00\x01\x02"),
            zstd_raw(b"not a vaporetto model at all\n"),
        ] {
            assert!(matches!(
                Tokenizer::check_zstd_model_bytes(&other),
                Err(crate::FormatError::Model(_))
            ));
            assert!(matches!(
                Tokenizer::from_zstd_model_bytes(&other),
                Err(crate::FormatError::Model(_))
            ));
        }
    }

    /// 分割点はモデル依存なので、結合結果（＝分割不変量）と正規化を検証する
    #[test]
    fn 分割結果の結合は正規化済みテキストと一致する() {
        let t = tokenizer();
        let tokens = t.tokenize("日本語の全文検索");
        assert!(!tokens.is_empty());
        assert_eq!(tokens.concat(), "日本語の全文検索");
    }

    #[test]
    fn 全角英数は半角小文字に正規化される() {
        let t = tokenizer();
        let joined = t.tokenize("ＡＰＩサーバーの構築").concat();
        assert!(joined.contains("api"), "joined={joined}");
        assert!(joined.contains("サーバー"));
        assert!(!joined.contains("ＡＰＩ"));
    }

    #[test]
    fn 半角英字は小文字化される() {
        let t = tokenizer();
        let joined = t.tokenize("Setoka Build Watch").concat();
        assert!(joined.contains("setoka"), "joined={joined}");
        assert!(joined.contains("build"));
    }

    #[test]
    fn 記号のみの_token_は除外される() {
        let t = tokenizer();
        let tokens = t.tokenize("こんにちは、世界！！ --- ");
        assert!(
            tokens
                .iter()
                .all(|t| t.chars().any(|c| c.is_alphanumeric())),
            "tokens={tokens:?}"
        );
        assert!(tokens.concat().contains("世界"));
    }

    #[test]
    fn 複数行は行ごとに処理される() {
        let t = tokenizer();
        let tokens = t.tokenize("一行目の文\n\n二行目の文\n");
        let joined = tokens.concat();
        assert!(joined.contains("一行目"));
        assert!(joined.contains("二行目"));
    }

    /// モデル・vaporetto 更新で分割が変わったら差分として現れるゴールデンテスト
    #[test]
    fn 分かち書きのスナップショット() {
        let t = tokenizer();
        insta::assert_debug_snapshot!(
            "tokenize_golden",
            t.tokenize("Markdownで書いた設計書を静的HTMLサイトに変換する")
        );
    }
}
