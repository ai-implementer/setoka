# URL

<urn:example:ＡＢＣ> と <file:/tmp/ＡＢＣ.md> と <tel:０９０> と <https://example.com/ＡＢＣ>

https://example.com/ＡＢＣ と www.example.com/ＡＢＣ は、裸の URL。**https://example.com/ＡＢＣ** も同じ。

[https://e.com/ＡＢＣ](https://e.com/) も、文言が URL なので同じ。[ABC](tel:０９０) は直す。

file:///tmp/_archive_/報告書（Ａ）.md の B と s3://bucket/_tmp_/資料Ａ.pdf

**file:///ＡＢＣ**の後ろのB と `https://e.com/`B

file:///tmp/~~old/資料Ａ.pdf と file:///tmp/~~archive~~/資料Ａ.pdf と s3://bucket/**/資料Ａ.pdf のB

**対象**s3://bucket/logs/**-Ａ.csv の B と ~~旧~~s3://b/~~-Ａ の B

***file:///ＡＢＣ***の B と ~~**file:///ＡＢＣ**~~の B と AB**file:///ＡＢＣ**のB

| **file:///ＡＢＣ**のB | \| **file:///ＡＢＣ**のB |
| --- | --- |

**対象**s3://b/**/Ａ と**対象**s3://b/**-Ａ の B

**s3://b/**のB

[www.e.com/ＡＢＣ](http://www.e.com/ＡＢＣ) も、整形した後の裸の URL なので同じ。[www.e.com/ABC](http://e.com/) は直す。

[tel:０９０](tel:０９０) も同じ。[ABC.md](ＡＢＣ.md) は直す。
