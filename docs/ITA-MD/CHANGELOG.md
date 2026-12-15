# ITA-MD standard changelog

Changes of the ITA-MD **standard** (the syntax and meaning of the directives).
Numbering: ITA-MD MAJOR.MINOR, described in chapter 2 of the
[handbook](handbook-ITA-MD.md). This changelog is separate from the md-files
tools changelog ([../../CHANGELOG.md](../../CHANGELOG.md)): the tool version
and the standard version change independently. Polish version:
[CHANGELOG.pl.md](CHANGELOG.pl.md).

Entry rules: a MAJOR entry holds the migration instructions for sources; a
MINOR entry lists the new keywords, options and capabilities; editorial
corrections of the handbook that do not change meaning are recorded with a date
under the current version.

## [1.2] - 2026-12-15

### Added
- English keywords equivalent to the Polish ones: `IF` (`JEŻELI`), `ELSE IF`
  (`ALBO JEŻELI`), `ELSE` (`W PRZECIWNYM RAZIE`), `END` (`KONIEC`), `ROW`
  (`WIERSZ`), `TABLE` (`TABELA`); options `stub: number|title|none`
  (`zaślepka: numer|tytuł|brak`) and `columns: level` (`kolumny: poziom`).
  Both languages give the same result, also mixed in one document; the
  canonical form (IMD-005) writes the options in the language of the keyword.
- Settings file `itamd.json` (found like the vocabulary, from the document's
  folder upward; keys in English or Polish): the stub texts (`stubs` /
  `zaślepki`), the ordered levels and the level fact (`levels` / `poziomy`),
  the known constants (`constants` / `stałe`).
- Default stubs without settings, in the language of the directive that stubs:
  `Not applicable.` / `not applicable` (English), `Nie dotyczy.` /
  `nie dotyczy` (Polish).
- Fact vocabulary with English keys (`name`, `description`, `facts`, `type`:
  `boolean`, `level`, `enum`, `values`, `label`) and the file name
  `itamd-vocabulary.json`, equivalent to the Polish ones.
- New codes: IMD-308 (TABLE without defined levels), IMD-507 (invalid
  settings file).

### Changed
- A constant is any identifier that starts with an uppercase letter; a fact
  starts with a lowercase letter or `_`. The fixed list of built-in constants
  is gone.
- Levels, their order and the level fact come from the settings file instead
  of being built in. Without levels an order comparison is IMD-403 and `TABLE`
  is IMD-308.
- Warning IMD-404 only when the allowed constants are known (settings,
  levels, enum values of the vocabulary).
- Migration from 1.0 and 1.1: chapter 20.1 of the handbook.

## [1.1] - 2026-11-29

### Added
- Unit anchors `{#id}` at the start of a block's text, internal links
  `[text](#id)` and external links `[text](https://…)`. The compiler leaves
  them unchanged, except that a stub carries no anchor; viewers turn anchors
  into element ids, and a link to a missing anchor is printed as plain text.
- Plain text (`plain`): the text without anchors and with ITA-MD links
  (`#id`, `https://…`) replaced by their text, for comparing content.
- New code IMD-801 (repeated anchor; mutually exclusive branches of one block
  may share an anchor).

## [1.0] - 2026-10-12

First version of the standard.

### Added
- Directives in the brackets `⟦ ⟧` (U+27E6, U+27E7) with the keywords
  `JEŻELI`, `ALBO JEŻELI`, `W PRZECIWNYM RAZIE`, `KONIEC`, `WIERSZ`, `TABELA`.
- Four kinds of directives: block (a working-note line `> 🔀 ⟦…⟧` followed by
  a blank line), inline, row (at the start of the first cell of a GFM table
  row) and table (`⟦TABELA · kolumny: poziom⟧`).
- The options `zaślepka: numer|tytuł|brak` and `kolumny: poziom`, separated by
  the middle dot `·`.
- Expressions: `or`, `and`, `not`, the comparisons `==`, `!=`, `<`, `<=`,
  `>`, `>=` (order only between levels), `in` and `not in` with a list of
  constants; a fixed list of built-in constants.
- Compilation semantics: the first true branch, the `W PRZECIWNYM RAZIE`
  branch or a stub with a fixed built-in sentence; the pass order blocks →
  rows → level tables → inline → clean-up; fail closed.
- The project's fact vocabulary in `itamd-slownik.json` (types `logiczny`,
  `poziom`, `wyliczeniowy`; labels and descriptions for viewers) and the fact
  set in JSON.
- Error catalogue IMD-001…IMD-701.
- Conformance levels: author, viewer (with a converter without compilation),
  compiler.

### Replaced
- Provisional markers in HTML comments (`<!-- @if … -->`, used briefly on
  2026-10-12, without a version number). Migration: chapter 20.3 of the
  handbook; leftovers are detected by error IMD-701.
