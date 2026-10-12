# ITA-MD

A standard of conditional directives in Markdown sources: one canonical text
from which a compiler produces a deliverable for each configuration.
Directives can be written in English (`IF`, `ELSE IF`, `ELSE`, `END`, `ROW`,
`TABLE`) or in Polish (`JEŻELI`, `ALBO JEŻELI`, `W PRZECIWNYM RAZIE`,
`KONIEC`, `WIERSZ`, `TABELA`); both give the same result.

| File | Contents |
|---|---|
| [handbook-ITA-MD.md](handbook-ITA-MD.md) | **The ITA-MD handbook** (primary, English): the single source of knowledge about the standard: syntax, meaning, settings, fact vocabulary, anchors and links, tool behaviour, error catalogue, authoring rules, migration, worked example |
| [podrecznik-ITA-MD.md](podrecznik-ITA-MD.md) | the same handbook in Polish (Podręcznik standardu ITA-MD) |
| [CHANGELOG.md](CHANGELOG.md) | the standard's changelog (ITA-MD MAJOR.MINOR), separate from the md-files version; Polish: [CHANGELOG.pl.md](CHANGELOG.pl.md) |
| [examples/](examples/) | the worked example of chapter 21: a service catalogue with settings, a fact vocabulary, the same source with English and Polish keywords, two fact sets |

Current version: **ITA-MD 1.2**.

Quick start:

```bash
mdread examples/catalogue.md                                               # source with decorated conditions
mdread --itamd-profile examples/facts-premium.json examples/catalogue.md   # deliverable for the Premium plan
md2html --itamd-profile examples/facts-basic.json examples/catalogue.md -o basic.html
md2docx --itamd-profile examples/facts-basic.json examples/katalog.md -o basic.docx
```
