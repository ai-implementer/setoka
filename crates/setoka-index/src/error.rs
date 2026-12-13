use std::path::PathBuf;

/// インデックス生成・ネイティブ検索のエラー
#[derive(Debug, thiserror::Error)]
pub enum IndexError {
    #[error("{path} の入出力に失敗しました: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error(transparent)]
    Core(#[from] setoka_core::CoreError),

    #[error(transparent)]
    Format(#[from] mikan::FormatError),

    #[error("term 辞書（fst）の構築に失敗しました: {0}")]
    Fst(#[from] fst::Error),

    #[error("fragment の直列化に失敗しました: {0}")]
    Json(#[from] serde_json::Error),

    #[error(
        "検索インデックス（{0}）がありません。`setoka build` を実行してください（search.enabled が true であること）"
    )]
    MissingIndex(PathBuf),

    #[error("セクション「{name}」はありません（指定できるのは: {}）", available.join(" / "))]
    UnknownSection {
        name: String,
        available: Vec<String>,
    },

    /// `search.dictionary` のモデルが vaporetto 0.6 以前の形式（v0.23 Phase 114 で vaporetto 0.7 に上げた。
    /// 0.6 の形式のモデルを指定したまま更新したサイトが当たる）
    #[error(
        "search.dictionary のモデル（{}）は vaporetto 0.6 以前の形式で、読めません。vaporetto の convert_bincode_model で 0.7 の形式に変換するか、vaporetto 0.7.0 のリリースに添付されたモデルに替えてください（docs の「設定」の search.dictionary）",
        path.display()
    )]
    LegacyDictionary { path: PathBuf },

    /// dist の検索インデックスのモデルが vaporetto 0.6 以前の形式（v0.23 Phase 114 より前の setoka で作った dist を
    /// `setoka search` で読んだ。直すのは作り直しで、モデルの変換ではない）
    #[error(
        "検索インデックス（{}）のモデルは古い形式です（v0.23 で分かち書きのモデルの形式が変わりました）。`setoka build` で作り直してください",
        .0.display()
    )]
    StaleIndexModel(PathBuf),

    /// `search.dictionary` のモデルを読めない（旧形式以外。壊れている・モデルでない等）
    #[error("search.dictionary のモデル（{}）を読めません: {source}", path.display())]
    Dictionary {
        path: PathBuf,
        #[source]
        source: mikan::FormatError,
    },
}

impl IndexError {
    /// `search.dictionary` のモデルの読み込みのエラーを、設定のキーとファイルを示すエラーに替える
    pub(crate) fn dictionary(path: &std::path::Path, err: mikan::FormatError) -> Self {
        match err {
            mikan::FormatError::LegacyModel => Self::LegacyDictionary {
                path: path.to_path_buf(),
            },
            source => Self::Dictionary {
                path: path.to_path_buf(),
                source,
            },
        }
    }

    pub(crate) fn io(path: impl Into<PathBuf>) -> impl FnOnce(std::io::Error) -> Self {
        let path = path.into();
        move |source| Self::Io { path, source }
    }
}
