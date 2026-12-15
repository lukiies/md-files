# ITA-MD standard handbook

| Field | Value |
|---|---|
| **Standard version** | ITA-MD 1.2 |
| **Handbook version** | 1.2 of 2026-12-15 |
| **Status** | In force |
| **Standard owner** | the md-files project |
| **Implementations** | md-files 0.7.0 (library `md-core`: compiler, the mdread viewer, the md2html and md2docx converters) |
| **Primary version** | this English handbook; the Polish version [podrecznik-ITA-MD.md](podrecznik-ITA-MD.md) has the same chapter numbering |
| **Standard changelog** | [CHANGELOG.md](CHANGELOG.md) (Polish: [CHANGELOG.pl.md](CHANGELOG.pl.md)); separate from the tool versions |
| **Examples** | folder [examples/](examples/) |

This handbook is the single source of knowledge about the standard. It describes the syntax and meaning of the directives, the settings file, the fact vocabulary, anchors and links, the behaviour of compilers, viewers and converters, the error catalogue, the authoring rules and migration. When an implementation behaves differently from the handbook, the handbook is right and the difference goes to chapter 22. When the Polish version differs from this one, this English version decides.

## Contents

1. [Purpose and the source → deliverable model](#1-purpose-and-the-source--deliverable-model)
2. [Versioning the standard](#2-versioning-the-standard)
3. [Conformance levels](#3-conformance-levels)
4. [Lexical rules](#4-lexical-rules)
5. [Grammar](#5-grammar)
6. [Directives](#6-directives)
7. [Nesting](#7-nesting)
8. [GFM tables](#8-gfm-tables)
9. [Expressions](#9-expressions)
10. [The settings file `itamd.json`](#10-the-settings-file-itamdjson)
11. [Fact vocabulary and fact sets](#11-fact-vocabulary-and-fact-sets)
12. [Anchors and links](#12-anchors-and-links)
13. [Compilation semantics](#13-compilation-semantics)
14. [Pass order and its consequences](#14-pass-order-and-its-consequences)
15. [Compiler behaviour: fail closed](#15-compiler-behaviour-fail-closed)
16. [Error catalogue](#16-error-catalogue)
17. [Authoring rules](#17-authoring-rules)
18. [Reading sources in mdread](#18-reading-sources-in-mdread)
19. [md2html and md2docx](#19-md2html-and-md2docx)
20. [Migration](#20-migration)
21. [Worked example: a service catalogue](#21-worked-example-a-service-catalogue)
22. [Implementation conformance](#22-implementation-conformance)
23. [Glossary](#23-glossary)
24. [Cheat sheet](#24-cheat-sheet)

### How to read this handbook

- Chapters 1–3: for everyone. What ITA-MD is, how it is versioned and what it requires from tools.
- Chapters 4–12 and 17: for you as an author of sources. How to write directives, expressions, settings, the fact vocabulary, anchors and links.
- Chapters 13–16: for you as an implementer of a compiler. Exact meaning, pass order, errors.
- Chapters 18–21: the md-files tools, migration and a complete example.

The words **MUST**, **MUST NOT**, **SHOULD** and **MAY** are normative: an absolute requirement, a prohibition, a recommendation, a possibility.

**The examples are tests.** Every code block with an ITA-MD example carries attributes in its header (after the language name) that the test suite of the `md-core` library reads: `expect=ok` (a correct example, without warnings), `expect=IMD-101` (exactly these diagnostic codes), `itamd-stripped` (the result of removing the directives), `itamd-output` (the result of compilation), `itamd-compile-error` (the expected compilation errors), `itamd-vocabulary`, `itamd-facts`, `itamd-settings` (a vocabulary, a fact set, settings) and `itamd-expression` (expressions). The attributes `vocabulary=` and `settings=` name the vocabulary and the settings an example is checked with. You see the attributes only in the handbook's source file; in the reader's view they are hidden. So every example in this handbook is checked against the implementation. The examples describe an invented domain: a service catalogue with the plans `Basic`, `Standard` and `Premium` and extras (express delivery, gift wrapping, parcel insurance).

---

## 1. Purpose and the source → deliverable model

### 1.1 Purpose

ITA-MD lets you maintain **one canonical text** (for example terms of service, a price list or a service catalogue) for many configurations. In the source text you mark in which configuration a block of text, a table row or a fragment of a sentence applies. A tool that knows the configuration produces a **deliverable** from that text: the document for one configuration.

### 1.2 Model

An `.md` file with directives is a **source**, like the source code of a program. A deliverable is the result of **compiling** the source for one **fact set** (for example: plan `Standard`, express delivery bought, no insurance).

```text
source (.md + directives)  +  fact set (JSON)  ──compiler──►  deliverable (.md)  ──►  field merge, PDF, DOCX
          ▲                         ▲
   project settings (itamd.json): stubs, levels, constants
   project fact vocabulary (itamd-vocabulary.json or itamd-slownik.json): which facts exist and of which type
```

Compilation is **deterministic**: the same source, the same settings and the same fact set always give a byte-identical deliverable. Compilation does **not** fill fields (for example `{{order.number}}`), does not compute amounts and does not include other files. Those are tasks of your project's tools, done after compilation.

### 1.3 Relation to the working-notes convention

ITA-MD extends the Markdown dialect of the md-files tools, in which an `.md` file is a source and the output document is a deliverable (the md-files README, "Source vs deliverable"). In this dialect a **working note** is a block quote whose first line starts with an emoji, usually with a label:

```markdown
> 📝 **[WORKING NOTE]** check the prices with the sales team
```

The md-files tools show notes in the viewer and strip them from output documents (md2docx by default, md2html with `--strip-notes`).

**An ITA-MD block directive line is a working note with the 🔀 emoji** (U+1F500, "shuffle"). Therefore:

- a tool that does not know ITA-MD but knows notes still keeps the directive line out of the output document;
- a viewer without ITA-MD support shows the directive line as a visible quote, so you see the condition;
- the 🔀 emoji is reserved: a quote that starts with 🔀 MUST be a correct directive line (error IMD-004).

**Recognising notes (md-files since 0.4.0).** A note is a quote whose first line after `>` starts with an **emoji**: a character from the Unicode symbol and pictograph blocks (U+1F000–U+1FAFF, U+2600–U+27BF, U+2300–U+23FF, U+2B00–U+2BFF and a few single characters, for example ℹ). Letters of any alphabet, quotation marks, dashes, the ellipsis and arrows are not emoji, so a quote `> "A quote…"` is an ordinary quote and stays in the document.

### 1.4 What ITA-MD does not do

- It has no variables, loops, file inclusion or computation.
- It does not fill `{{…}}` fields: merging values always happens **after** compilation, so a field in a stubbed unit disappears with it.
- It does not replace your project's fact vocabulary or settings: the standard defines syntax and meaning; which facts, levels and stubs exist is decided by your project (chapters 10 and 11).

---

## 2. Versioning the standard

### 2.1 Version number

The standard has the number **ITA-MD MAJOR.MINOR**.

| Part | When it grows | Effect on sources |
|---|---|---|
| **MAJOR** | a change of the syntax or meaning of an existing directive, option or rule | sources need **migration** (with instructions in the changelog) |
| **MINOR** | a new keyword, a new option or a new capability | existing sources keep working; what the project must declare is described in chapter 20 |

Editorial corrections of the handbook that do not change meaning do not change the number; the changelog records them with a date.

### 2.2 Backward compatibility

- A source conforming to ITA-MD 1.x conforms in every version 1.y with y ≥ x; chapter 20.1 says what your project declares in the settings file when it moves to 1.2.
- A tool that supports 1.y accepts sources, vocabularies and settings of 1.x.
- A source that uses a capability of 1.y in a 1.x tool gives errors (for example IMD-002 for a new keyword). The compiler stops (chapter 15), so an older tool never silently produces a wrong deliverable.

### 2.3 Declaring the version

- **Your project** declares the version in the fact vocabulary file and in the settings file: `"standard": "ITA-MD 1.2"` (chapters 10 and 11). A vocabulary with another major version (MAJOR) gives error IMD-502. Files with `"ITA-MD 1.0"`, `"ITA-MD 1.1"` and `"ITA-MD 1.2"` are accepted (the same major version).
- **Tools** declare the version they support: `md_core::itamd::STANDARD` in md-files. Every implementation (for example a document generator of another project) MUST declare the version it implements.

### 2.4 Changelog

Changes of the standard are recorded in [CHANGELOG.md](CHANGELOG.md) (English) and [CHANGELOG.pl.md](CHANGELOG.pl.md) (Polish) in this folder. They are **separate** from the md-files tools changelog: the md-files version (for example 0.7.0) and the standard version (ITA-MD 1.2) change independently.

### 2.5 History

| Version | Date | Description |
|---|---|---|
| provisional (no number) | 2026-10-12 | Markers in HTML comments (`<!-- @if … -->`). Withdrawn; migration in chapter 20.3. |
| **ITA-MD 1.0** | 2026-10-12 | `⟦…⟧` directives based on the working-notes convention; Polish keywords. |
| **ITA-MD 1.1** | 2026-11-29 | Unit anchors `{#id}`, internal links `[text](#id)`, text without anchors and links (`plain`), error IMD-801. |
| **ITA-MD 1.2** | 2026-12-15 | English keywords equivalent to the Polish ones; settings file `itamd.json` (stubs, levels, constants); a constant is an identifier that starts with an uppercase letter; vocabulary keys in Polish or English; errors IMD-308 and IMD-507. |

---

## 3. Conformance levels

The standard distinguishes three roles. One tool can have several (mdread is a viewer and, in the profile preview, a compiler).

### 3.1 Author (a conforming source)

A source **conforms** to ITA-MD 1.2 when checking it (for example with `md_core::itamd::check_with`) with your project's settings and vocabulary reports no error. A source SHOULD also be in **canonical form** (no IMD-005 warnings) and SHOULD belong to a project that has a fact vocabulary (chapter 11) and, when it uses levels, a settings file (chapter 10).

### 3.2 Viewer and converter without compilation

A viewer (for example mdread, md2html without options):

- MUST ignore directives in code blocks, code spans and HTML comments (4.9);
- MUST show **all** branches and MUST NOT evaluate conditions or hide text by default;
- MUST show directives so that the reader recognises them (literally or as decorations);
- SHOULD report diagnostics with the codes of the catalogue (chapter 16);
- MAY let you hide the decorations (the text of all branches stays visible);
- MAY offer a preview compiled for a fact set; in that mode it is a compiler (3.3).

A converter without compilation (md2html `--strip-notes`, md2docx without `--itamd-profile`) produces a document from the source but does not compile it. Such a converter:

- MUST remove block directive lines (with one blank line after each) and the inline and row directives, keeping the text of **all** branches;
- MUST warn that the file is a source, not a deliverable; the md-files tools say: `the file contains ITA-MD 1.2 directives — it is a source, not a deliverable; use a compiler` (in the Polish interface: `plik zawiera dyrektywy ITA-MD 1.2 — to źródło, nie egzemplarz; użyj kompilatora`);
- MUST NOT present the result as a deliverable (md2docx with `--final` refuses to convert, chapter 19).

### 3.3 Compiler

A compiler:

- MUST implement the full grammar (chapter 5) in both keyword languages and the meaning (chapters 13–14), including the pass order and the stub texts (from the settings or the defaults, 13.2);
- MUST read the settings file (chapter 10) and the fact vocabulary (chapter 11) when they are available;
- MUST work **fail closed** (chapter 15): every error of the source, the settings, the vocabulary, the fact set or the evaluation stops compilation, and no deliverable is produced;
- MUST be deterministic;
- MUST report problems with the codes of the catalogue (chapter 16) and the source line number;
- MUST check the fact set against your project's vocabulary when the vocabulary is available;
- MUST leave anchors and links unchanged, except that a stub carries no anchor (chapter 12);
- MAY do project-specific processing before and after compilation (for example cutting out a part of the document), as long as it does not change the meaning of the directives.

---

## 4. Lexical rules

### 4.1 Encoding

A source is UTF-8 text. A BOM at the start of the file is ignored. LF and CRLF line endings are equivalent; the compiler produces the deliverable with LF endings. Polish keywords are written in NFC-normalised form (the letter "Ż" as one character U+017B, not "Z" with a combining dot).

### 4.2 Brackets

A directive starts with `⟦` (U+27E6 MATHEMATICAL LEFT WHITE SQUARE BRACKET) and ends with `⟧` (U+27E7). The brackets:

- do not nest: the first `⟧` after `⟦` closes the directive;
- must be on the same line (IMD-001);
- outside code appear **only** as directives. A lone `⟧` is IMD-003, and `⟦` without a keyword is IMD-002. To write a bracket in text, put it in a code span, for example `` `⟦` ``;
- similar characters (for example 〚 U+301A, [[ ]]) are not directive brackets and stay in the text as ordinary characters.

### 4.3 Keywords in two languages

Every keyword has an English and a Polish form. Both are **equivalent**: they mean the same and give the same compilation result, also when one document uses both languages.

| English | Polish | Meaning | Expression | Options |
|---|---|---|---|---|
| `IF` | `JEŻELI` | start of a condition (first branch) | required | block: stub |
| `ELSE IF` | `ALBO JEŻELI` | another branch with a condition | required | none |
| `ELSE` | `W PRZECIWNYM RAZIE` | a branch without a condition, the last one | none | none |
| `END` | `KONIEC` | end of the condition | none | none |
| `ROW` | `WIERSZ` | condition of a table row | required | stub |
| `TABLE` | `TABELA` | projection of table columns | none | columns (required) |

The keyword comes right after `⟦`, in uppercase letters, the Polish ones with Polish characters. Then comes a space and the expression, or `⟧` at once. `⟦if …⟧`, `⟦If …⟧`, `⟦JEZELI …⟧` and `⟦IFx⟧` are not directives (IMD-002).

The same fragment in both languages:

```markdown itamd id=pair-en expect=ok
> 🔀 ⟦IF express · stub: number⟧

4. **Express delivery.** We ship the parcel on the day of the order.
> 🔀 ⟦END⟧


We ⟦IF gift_wrap⟧gift-wrap your order⟦ELSE⟧ship your order in a plain box⟦END⟧.
```

```markdown itamd id=pair-pl expect=ok
> 🔀 ⟦JEŻELI express · zaślepka: numer⟧

4. **Express delivery.** We ship the parcel on the day of the order.
> 🔀 ⟦KONIEC⟧


We ⟦JEŻELI gift_wrap⟧gift-wrap your order⟦W PRZECIWNYM RAZIE⟧ship your order in a plain box⟦KONIEC⟧.
```

```json itamd-facts id=f-pair
{"express": false, "gift_wrap": true}
```

Without a settings file the stub has the default text in the language of the keyword of the directive that stubs (13.2): in English `Not applicable.`, in Polish `Nie dotyczy.`.

```markdown itamd-output source=pair-en facts=f-pair
4. Not applicable.

We gift-wrap your order.
```

```markdown itamd-output source=pair-pl facts=f-pair
4. Nie dotyczy.

We gift-wrap your order.
```

With a settings file that defines the stub texts (`set-full`, chapter 10), both sources give a byte-identical deliverable:

```markdown itamd-output source=pair-en facts=f-pair settings=set-full
4. Not available in your plan.

We gift-wrap your order.
```

```markdown itamd-output source=pair-pl facts=f-pair settings=set-full
4. Not available in your plan.

We gift-wrap your order.
```

The other pairs (`ELSE IF` = `ALBO JEŻELI`, `ROW` = `WIERSZ`, `TABLE` = `TABELA`, `stub: title` = `zaślepka: tytuł`, `stub: none` = `zaślepka: brak`, `columns: level` = `kolumny: poziom`):

```markdown itamd id=pair2-en expect=ok settings=set-levels
> 🔀 ⟦TABLE · columns: level⟧

| Service | Basic | Standard | Premium |
|---|---|---|---|
| Orders included | 20 | 100 | unlimited |
| Phone support | — | business days | 24/7 |

| No. | Extra | Fee |
|---|---|---|
| ⟦ROW insurance · stub: title⟧**1** | Parcel insurance | 1% of the value |
| ⟦ROW gift_wrap⟧**2** | Gift wrapping | €2 |

> 🔀 ⟦IF delivery == Courier · stub: none⟧

The courier calls before delivery.
> 🔀 ⟦ELSE IF delivery == Pickup⟧

The parcel waits at the pickup point for seven days.
> 🔀 ⟦END⟧
```

```markdown itamd id=pair2-pl expect=ok settings=set-levels
> 🔀 ⟦TABELA · kolumny: poziom⟧

| Service | Basic | Standard | Premium |
|---|---|---|---|
| Orders included | 20 | 100 | unlimited |
| Phone support | — | business days | 24/7 |

| No. | Extra | Fee |
|---|---|---|
| ⟦WIERSZ insurance · zaślepka: tytuł⟧**1** | Parcel insurance | 1% of the value |
| ⟦WIERSZ gift_wrap⟧**2** | Gift wrapping | €2 |

> 🔀 ⟦JEŻELI delivery == Courier · zaślepka: brak⟧

The courier calls before delivery.
> 🔀 ⟦ALBO JEŻELI delivery == Pickup⟧

The parcel waits at the pickup point for seven days.
> 🔀 ⟦KONIEC⟧
```

```json itamd-facts id=f-pair2
{"plan": "Standard", "insurance": false, "gift_wrap": false, "delivery": "Pickup"}
```

```markdown itamd-output source=pair2-en facts=f-pair2 settings=set-levels
| Service | Standard |
| --- | --- |
| Orders included | 100 |
| Phone support | business days |

| No. | Extra | Fee |
|---|---|---|
| **1** | Parcel insurance | not applicable |

The parcel waits at the pickup point for seven days.
```

```markdown itamd-output source=pair2-pl facts=f-pair2 settings=set-levels
| Service | Standard |
| --- | --- |
| Orders included | 100 |
| Phone support | business days |

| No. | Extra | Fee |
|---|---|---|
| **1** | Parcel insurance | nie dotyczy |

The parcel waits at the pickup point for seven days.
```

**Both languages in one document** are allowed, also within one block. A block's stub has the language of its opening directive (`JEŻELI` below):

```markdown itamd id=mixed-doc expect=ok
> 🔀 ⟦JEŻELI express⟧

4. **Express delivery.** We ship the parcel on the day of the order.
> 🔀 ⟦END⟧


We ⟦IF gift_wrap⟧gift-wrap your order⟦W PRZECIWNYM RAZIE⟧ship your order in a plain box⟦KONIEC⟧.
```

```markdown itamd-output source=mixed-doc facts=f-pair
4. Nie dotyczy.

We gift-wrap your order.
```

Recommendation: one keyword language per document (authoring rule 13).

### 4.4 Middle dot

Options are separated from the expression and from each other by a **middle dot** "·" (U+00B7) with spaces around it: ` · `. Other characters (•, ∙, ⋅, `|`, `;`, `,`) are not separators: they become part of the expression and give a syntax error (IMD-401) or an unknown option (IMD-006).

### 4.5 Options

An option has the form `name: value`. There are two options, each in two languages:

| Option (English) | Option (Polish) | Values | Where | Default |
|---|---|---|---|---|
| `stub` | `zaślepka` | `number`, `title`, `none` = `numer`, `tytuł`, `brak` | block `IF`/`JEŻELI`, `ROW`/`WIERSZ` | block: `number`; row: `none` |
| `columns` | `kolumny` | `level` = `poziom` | `TABLE`/`TABELA` (required) | — |

You write options in the language of the directive's keyword. An option in the other language works, but it is a non-canonical form (IMD-005 with the canonical form, 4.6).

### 4.6 Spacing and canonical form

The **canonical form** has one space wherever the grammar expects one and no other spacing, with the options in the language of the keyword:

- one space between the keyword and the expression, no space before `⟧`;
- ` · ` before each option, `: ` inside an option;
- in an expression one space around operators, `, ` in a list, no spaces inside brackets;
- the option name and value in the same language as the keyword.

Inside the brackets `⟦ ⟧`, extra or missing spaces and options in the other language do not change the meaning: the directive works, and the tool reports warning IMD-005 with the canonical form. The **shape of a block directive line** (4.7), however, is strict: every deviation is error IMD-004.

```markdown itamd id=canon expect=ok settings=set-levels
> 🔀 ⟦IF plan >= Standard and not express · stub: title⟧

### 2a. Standard delivery in your plan
> 🔀 ⟦END⟧
```

```markdown itamd id=non-canon expect=IMD-005
Delivery ⟦IF  express⟧within 24 hours⟦END ⟧.
```

```markdown itamd id=mixed-options expect=IMD-005
> 🔀 ⟦IF express · zaślepka: brak⟧

Express parcels leave the same day.
> 🔀 ⟦END⟧
```

### 4.7 Block directive line

A block directive and a table directive stand on a line of their own with exactly this shape:

```text
<indent>> 🔀 ⟦…⟧
```

- `<indent>`: zero or more **spaces** (a tab is IMD-004). The indent puts the directive at the same place in the document structure as the content it controls (for example inside a list item).
- `>`, then **exactly one space**, then 🔀 (U+1F500, **without** the variation selector U+FE0F), then **exactly one space**, then **one** directive.
- After the directive only whitespace may follow.

Wrong lines (each gives IMD-004):

```markdown itamd id=line-two-spaces expect=IMD-004
> 🔀 ⟦IF express · stub: none⟧

Text that depends on express delivery.
>  🔀 ⟦END⟧
```

```markdown itamd id=line-no-space expect=IMD-004
> 🔀 ⟦IF express · stub: none⟧

Text that depends on express delivery.
> 🔀⟦END⟧
```

```markdown itamd id=line-fe0f expect=IMD-004
> 🔀 ⟦IF express · stub: none⟧

Text that depends on express delivery.
> 🔀️ ⟦END⟧
```

```markdown itamd id=line-text-after expect=IMD-004
> 🔀 ⟦END⟧ end of the delivery block
```

```markdown itamd id=line-no-directive expect=IMD-004
> 🔀 a directive was meant to be here
```

When the directive on a wrong line is readable (the problem is only spacing, indent or U+FE0F), tools still recognise it, so that one error does not cause an avalanche of others; the source is non-conforming nonetheless.

### 4.8 Mandatory blank line

After every block directive line and table directive line there MUST be a blank line (IMD-105), for two reasons:

1. In Markdown, a line right after a quote without a blank line would be pulled into the quote (lazy continuation), so the content would become part of the note.
2. The compiler and the converters remove **the directive line together with one blank line after it**. So the output has exactly the layout a source written without directives would have.

Consequence for you as an author: when `⟦END⟧` stands right under the content and a blank line should remain after the block, write **two** blank lines after the `⟦END⟧` line.

```markdown itamd id=blank-line expect=ok
Before the block.

> 🔀 ⟦IF gift_wrap⟧

6. **Gift wrapping.** We wrap your order in decorative paper.
> 🔀 ⟦END⟧


After the block.
```

After removing the directives:

```markdown itamd-stripped source=blank-line
Before the block.

6. **Gift wrapping.** We wrap your order in decorative paper.

After the block.
```

Without the blank line:

```markdown itamd id=no-blank-line expect=IMD-105
> 🔀 ⟦IF gift_wrap⟧
6. **Gift wrapping.** We wrap your order in decorative paper.
> 🔀 ⟦END⟧
```

### 4.9 Where directives do not apply

There are no directives in **code blocks** (fenced and indented), in **code spans** (`` `…` ``) or in **HTML comments**. What is code is decided by the Markdown parser (CommonMark with GFM extensions), not by how a line looks. So a document can show directives as examples, like this handbook does.

````markdown itamd id=code expect=ok
The closing directive is written `⟦END⟧` or `⟦KONIEC⟧`.

```markdown
> 🔀 ⟦IF plan >= Premium⟧
```

<!-- ⟦IF this is only a comment⟧ -->
````

---

## 5. Grammar

### 5.1 Notation

EBNF: `=` definition, `,` sequence, `|` alternative, `[ … ]` optional, `{ … }` zero or more times, `"…"` literal text, `(* … *)` comment.

### 5.2 Document and lines

```text
source              = { line } ;
line                = code-line | block-line | text-line ;
                      (* code-line: a line in a code block or a block HTML comment; it holds no directives *)

block-line          = indent , ">" , " " , EMOJI , " " , block-directive , { white } ;
indent              = { " " } ;
EMOJI               = ? the character U+1F500 ? ;
block-directive     = "⟦" , ( block-if | else-if | else | end | table ) , "⟧" ;
block-if            = ( "IF" , " " , expression , [ " · " , stub-en ]
                      | "JEŻELI" , " " , expression , [ " · " , stub-pl ] ) ;
else-if             = ( "ELSE IF" | "ALBO JEŻELI" ) , " " , expression ;
else                = "ELSE" | "W PRZECIWNYM RAZIE" ;
end                 = "END" | "KONIEC" ;
table               = "TABLE" , " · " , "columns: level"
                    | "TABELA" , " · " , "kolumny: poziom" ;

text-line           = { char | inline-directive | row-directive } ;
                      (* outside code spans and HTML comments *)
inline-directive    = "⟦" , ( ( "IF" | "JEŻELI" ) , " " , expression
                            | ( "ELSE IF" | "ALBO JEŻELI" ) , " " , expression
                            | "ELSE" | "W PRZECIWNYM RAZIE"
                            | "END" | "KONIEC" ) , "⟧" ;
row-directive       = "⟦" , ( "ROW" , " " , expression , [ " · " , stub-en ]
                            | "WIERSZ" , " " , expression , [ " · " , stub-pl ] ) , "⟧" ;
stub-en             = "stub: " , ( "number" | "title" | "none" ) ;
stub-pl             = "zaślepka: " , ( "numer" | "tytuł" | "brak" ) ;
char                = ? any character except "⟦" and "⟧" ? ;
white               = " " | ? tab ? ;
```

The grammar describes the canonical form. Spacing inside the brackets and options in the other language follow the rule of 4.6. Anchors and links (chapter 12) are ordinary text of a line.

### 5.3 Expression

```text
expression    = disjunction ;
disjunction   = conjunction , { "or" , conjunction } ;
conjunction   = negation , { "and" , negation } ;
negation      = "not" , negation | comparison ;
comparison    = term , [ operator , term | "in" , list | "not" , "in" , list ] ;
operator      = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
term          = fact | constant | "True" | "False" | "(" , expression , ")" ;
list          = "[" , constant , { "," , constant } , "]" ;

fact          = ( lowercase | "_" ) , { letter | digit | "_" } ;   (* e.g. plan, gift_wrap *)
constant      = uppercase , { letter | digit | "_" } ;              (* e.g. Premium, Courier; except True and False *)
letter        = uppercase | lowercase ;
uppercase     = "A" … "Z" ;
lowercase     = "a" … "z" ;                                         (* no accented letters *)
digit         = "0" … "9" ;
```

The expression words (`and`, `or`, `not`, `in`, `True`, `False`) are written exactly like this, with either keyword language. An identifier that starts with an **uppercase letter** is a **constant**, never a fact; one that starts with a lowercase letter or `_` is a **fact**. The standard has no built-in list of constants: your project may list the allowed constants in the settings file (10.4), and the values of levels and of enum facts are constants known from the settings and the vocabulary.

### 5.4 Rules that EBNF does not express

| Rule | Code when broken |
|---|---|
| A blank line follows a block directive line or a table directive line | IMD-105 |
| A block `IF` has its `END`; `ELSE IF` and `ELSE` stand inside a block, `ELSE` is the last branch (the same for the Polish equivalents) | IMD-101…104 |
| The lines of one block have the same indent | IMD-106 (warning) |
| Inline directives are balanced within a line and within one table cell | IMD-201…205 |
| `ROW` stands at the very start of the first cell of a table data row; one per row | IMD-301, IMD-302 |
| `TABLE` stands on a block line and a table with level values in its header follows (after blank lines); the levels are defined in the settings | IMD-303, IMD-304, IMD-307, IMD-308 |
| Every fact belongs to your project's fact vocabulary | IMD-402 |
| Order comparisons only between level values | IMD-403 |
| An anchor appears only once in the source, except in mutually exclusive branches of one block | IMD-801 |
| A block with stub `number` or `title` starts with a designated unit and covers one unit | IMD-601, IMD-602 |

---

## 6. Directives

The examples in this chapter use English keywords; the Polish ones work the same way (4.3).

### 6.1 Block directive

It covers the lines between directive lines. Branches: `IF` (first), any number of `ELSE IF`, optionally `ELSE` (last), always `END`.

```markdown itamd id=block expect=ok settings=set-levels
> 🔀 ⟦IF plan >= Standard⟧

6. **Priority support.** We handle requests within one business day.
> 🔀 ⟦END⟧
```

The deliverable for plan `Standard` and for plan `Basic`:

```json itamd-facts id=f-standard
{"plan": "Standard", "express": false}
```

```json itamd-facts id=f-basic
{"plan": "Basic", "express": false}
```

```markdown itamd-output source=block facts=f-standard settings=set-levels
6. **Priority support.** We handle requests within one business day.
```

```markdown itamd-output source=block facts=f-basic settings=set-levels
6. Not applicable.
```

With branches:

```markdown itamd id=block-branches expect=ok
> 🔀 ⟦IF plan == Premium⟧

3. Your account manager takes your requests, also by phone.
> 🔀 ⟦ELSE IF plan == Standard⟧

3. We take requests by phone on business days.
> 🔀 ⟦ELSE⟧

3. We take requests only through the web form.
> 🔀 ⟦END⟧
```

```markdown itamd-output source=block-branches facts=f-standard
3. We take requests by phone on business days.
```

```markdown itamd-output source=block-branches facts=f-basic
3. We take requests only through the web form.
```

Errors:

```markdown itamd id=block-no-end expect=IMD-101
> 🔀 ⟦IF express⟧

6. **Express delivery.** Dispatch on the day of the order.
```

```markdown itamd id=end-without-if expect=IMD-102
6. **Express delivery.** Dispatch on the day of the order.
> 🔀 ⟦END⟧
```

```markdown itamd id=elseif-outside expect=IMD-103
> 🔀 ⟦ELSE IF plan == Standard⟧

3. Requests by phone.
```

```markdown itamd id=branch-after-else expect=IMD-104
> 🔀 ⟦IF plan == Premium⟧

3. Account manager.
> 🔀 ⟦ELSE⟧

3. Web form.
> 🔀 ⟦ELSE IF plan == Standard⟧

Phone on business days.
> 🔀 ⟦END⟧
```

```markdown itamd id=indent-differs expect=IMD-106
> 🔀 ⟦IF gift_wrap · stub: none⟧

1. Gift wrapping.
   > 🔀 ⟦END⟧
```

### 6.2 Inline directive

It covers a fragment of text on one line or in one table cell. A branch whose condition is false disappears without a trace (an inline directive has no stub).

```markdown itamd id=inline expect=ok settings=set-levels
Support covers ⟦IF plan >= Standard⟧the web form and the phone⟦ELSE⟧the web form⟦END⟧.
```

```markdown itamd-output source=inline facts=f-standard settings=set-levels
Support covers the web form and the phone.
```

```markdown itamd-output source=inline facts=f-basic settings=set-levels
Support covers the web form.
```

A chain of branches and nesting:

```markdown itamd id=inline-chain expect=ok
Users: ⟦IF plan == Basic⟧**1** account⟦ELSE IF plan == Standard⟧**5** accounts⟦ELSE⟧unlimited accounts⟦IF express⟧ (including an express warehouse account)⟦END⟧⟦END⟧.
```

```json itamd-facts id=f-premium
{"plan": "Premium", "express": true}
```

```markdown itamd-output source=inline-chain facts=f-standard
Users: **5** accounts.
```

```markdown itamd-output source=inline-chain facts=f-premium
Users: unlimited accounts (including an express warehouse account).
```

Errors:

```markdown itamd id=inline-no-end expect=IMD-201
Delivery ⟦IF express⟧includes a courier.
```

```markdown itamd id=inline-end-without expect=IMD-202
Delivery includes a courier⟦END⟧.
```

```markdown itamd id=inline-else-without expect=IMD-203
You collect the parcel ⟦ELSE⟧at the pickup point.
```

```markdown itamd id=inline-after-else expect=IMD-204
Contact: ⟦IF plan == Premium⟧account manager⟦ELSE⟧web form⟦ELSE IF plan == Standard⟧phone⟦END⟧.
```

```markdown itamd id=inline-stub expect=IMD-008
Delivery by courier⟦IF express · stub: none⟧ express⟦END⟧.
```

```markdown itamd id=inline-cells expect=IMD-205
| Service | Description | Notes |
|---|---|---|
| Delivery | ⟦IF express⟧express | within 24 hours⟦END⟧ |
```

An inline directive **does not continue on the next line**: each line is balanced on its own. A paragraph of several lines needs a separate directive on each line, or a block directive.

### 6.3 Row directive

It stands at the **very start of the first cell** of a data row of a GFM table. The row starts with `|`. When the condition is false the row disappears (default), or it stays with a stub in a cell (`stub: number`, `stub: title`, chapter 13.3).

```markdown itamd id=row expect=ok
| No. | Extra | Fee |
|---|---|---|
| ⟦ROW gift_wrap · stub: number⟧**5.1** | Gift wrapping | **€2** |
| ⟦ROW insurance · stub: title⟧**5.2** | Parcel insurance | **1%** of the value |
| ⟦ROW insurance⟧**5.3** | Insurance, each further parcel | **0.5%** of the value |
```

```json itamd-facts id=f-no-extras
{"gift_wrap": false, "insurance": false}
```

```markdown itamd-output source=row facts=f-no-extras
| No. | Extra | Fee |
|---|---|---|
| **5.1** | not applicable |  |
| **5.2** | Parcel insurance | not applicable |
```

Errors:

```markdown itamd id=row-second-cell expect=IMD-301
| No. | Extra |
|---|---|
| **5.1** | ⟦ROW gift_wrap⟧Gift wrapping |
```

```markdown itamd id=row-not-at-start expect=IMD-301
| No. | Extra |
|---|---|
| **5.1** ⟦ROW gift_wrap⟧ | Gift wrapping |
```

```markdown itamd id=row-header expect=IMD-301
| ⟦ROW gift_wrap⟧No. | Extra |
|---|---|
| **5.1** | Gift wrapping |
```

```markdown itamd id=row-outside-table expect=IMD-301
⟦ROW gift_wrap⟧Gift wrapping.
```

```markdown itamd id=row-two expect=IMD-302
| No. | Extra |
|---|---|
| ⟦ROW gift_wrap⟧⟦ROW insurance⟧**5** | Extras |
```

```markdown itamd id=row-block-line expect=IMD-306
> 🔀 ⟦ROW gift_wrap⟧

| No. | Extra |
|---|---|
| **5.1** | Gift wrapping |
```

```markdown itamd id=row-no-expression expect=IMD-010
| No. | Extra |
|---|---|
| ⟦ROW · stub: number⟧**5.1** | Gift wrapping |
```

### 6.4 Table directive

`> 🔀 ⟦TABLE · columns: level⟧` before a table whose header names the levels defined in the settings file (10.3). The deliverable keeps the first column, the columns without a level value, and the column of the configuration's level (the level fact from the settings, here `plan`). Rows with an empty level cell ("—") disappear (13.4).

```markdown itamd id=table expect=ok settings=set-levels
> 🔀 ⟦TABLE · columns: level⟧

| Aspect | Basic | Standard | Premium |
|---|---|---|---|
| Requests | web form | web form and phone | account manager |
| Monthly report | — | — | included |
```

```markdown itamd-output source=table facts=f-standard settings=set-levels
| Aspect | Standard |
| --- | --- |
| Requests | web form and phone |
```

```markdown itamd-output source=table facts=f-premium settings=set-levels
| Aspect | Premium |
| --- | --- |
| Requests | account manager |
| Monthly report | included |
```

Errors:

```markdown itamd id=table-inline expect=IMD-303 settings=set-levels
The table below ⟦TABLE · columns: level⟧ concerns the plans.
```

```markdown itamd id=table-no-table expect=IMD-304 settings=set-levels
> 🔀 ⟦TABLE · columns: level⟧

A table was meant to be here.
```

```markdown itamd id=table-no-option expect=IMD-305 settings=set-levels
> 🔀 ⟦TABLE⟧

| Aspect | Basic | Standard |
|---|---|---|
| Requests | web form | phone |
```

```markdown itamd id=table-no-level-columns expect=IMD-307 settings=set-levels
> 🔀 ⟦TABLE · columns: level⟧

| Aspect | Description |
|---|---|
| Requests | web form |
```

Without a settings file with levels, the table directive has nothing to project (IMD-308):

```markdown itamd id=table-no-levels expect=IMD-308
> 🔀 ⟦TABLE · columns: level⟧

| Aspect | Basic | Standard | Premium |
|---|---|---|---|
| Requests | web form | web form and phone | account manager |
```

### 6.5 Errors common to all directives

```markdown itamd id=unclosed expect=IMD-001
The price list sets the scope⟦IF express, and the terms set the deadlines.
```

```markdown itamd id=keyword-case expect=IMD-002,IMD-202
The scope ⟦if express⟧and the deadlines⟦END⟧ are in the price list.
```

```markdown itamd id=keyword-case-pl expect=IMD-002,IMD-202
The scope ⟦jeżeli express⟧and the deadlines⟦KONIEC⟧ are in the price list.
```

```markdown itamd id=lone-bracket expect=IMD-003
Fee ⟧ in the text.
```

```markdown itamd id=unknown-option expect=IMD-006
> 🔀 ⟦IF express · colour: green⟧

1. Express delivery.
> 🔀 ⟦END⟧
```

```markdown itamd id=unknown-value expect=IMD-007
> 🔀 ⟦IF express · stub: titel⟧

1. Express delivery.
> 🔀 ⟦END⟧
```

```markdown itamd id=option-not-here expect=IMD-008
> 🔀 ⟦IF plan == Premium⟧

3. Account manager.
> 🔀 ⟦ELSE IF plan == Standard · stub: number⟧

3. Phone on business days.
> 🔀 ⟦END⟧
```

```markdown itamd id=option-twice expect=IMD-009
> 🔀 ⟦IF express · stub: number · stub: none⟧

1. Express delivery.
> 🔀 ⟦END⟧
```

```markdown itamd id=no-expression expect=IMD-010
> 🔀 ⟦IF⟧

1. Express delivery.
> 🔀 ⟦END⟧
```

```markdown itamd id=superfluous-expression expect=IMD-011
> 🔀 ⟦IF express⟧

1. Express delivery.
> 🔀 ⟦END express⟧
```

---

## 7. Nesting

- Blocks nest without limit. An inner block lies entirely within one branch of the outer block.
- A block may contain inline, row and table directives.
- Inline directives nest within a line (example in 6.2).
- The lines of one block SHOULD have the same indent (IMD-106). The indent shows where the block sits in the document structure (a list, an item, a nesting level).
- A block does not start or end inside a table: a directive line between rows would end the table (chapter 8).

```markdown itamd id=nested expect=ok settings=set-levels
> 🔀 ⟦IF express⟧

## 4. Express delivery: prices

| Zone | Fee |
|---|---:|
| City | €5 |
| ⟦ROW insurance⟧City with insurance | €7 |

> 🔀 ⟦IF gift_wrap · stub: none⟧

**Gift parcels**⟦IF plan >= Standard⟧ (free of charge in the Standard and Premium plans)⟦END⟧: we wrap them on the day of the order.
> 🔀 ⟦END⟧

> 🔀 ⟦END⟧
```

```json itamd-facts id=f-nested
{"express": true, "insurance": false, "gift_wrap": true, "plan": "Premium"}
```

```markdown itamd-output source=nested facts=f-nested settings=set-levels
## 4. Express delivery: prices

| Zone | Fee |
|---|---:|
| City | €5 |

**Gift parcels** (free of charge in the Standard and Premium plans): we wrap them on the day of the order.
```

---

## 8. GFM tables

**Why the row directive stands in a cell.** A quote line (and so a block directive line) between table rows **ends the table** in a GFM parser. The following rows become an ordinary paragraph. That is why you write a row condition inside the first cell, not on a line of its own.

The following example shows the effect of the wrong form: the "row" `| Express | €5 |` is no longer a table row. The tool reports IMD-602, because the block with the default stub starts with a paragraph, not with a designated unit.

```markdown itamd id=block-in-table expect=IMD-602
| Plan | Fee |
|---|---|
| Basic | €10 |
> 🔀 ⟦IF express⟧

| Express | €5 |
> 🔀 ⟦END⟧
```

Table rules:

- A row directive stands in a **data** row (not the header: the header row cannot disappear) and in the **first** cell, at its very start. The row starts with `|`.
- One row, one `ROW`/`WIERSZ` directive.
- Inline directives in cells are allowed, but each `⟦IF⟧ … ⟦END⟧` group fits in one cell (IMD-205), otherwise compilation would remove the `|` separator.
- The table directive projects columns by the header: a column is a level column when its header contains a level value from the settings as a separate word (`**Premium** plus` yes, `PremiumPlus` no).
- A row written by the compiler has the form `| a | b |` (cells separated by ` | `). This applies to stubbed rows and to tables projected by `TABLE` (including the alignment row, for example `| --- | --: |`).

---

## 9. Expressions

### 9.1 Values

| Term | Value |
|---|---|
| boolean fact | `true` or `false` from the fact set |
| text fact (level, enum) | text from the fact set; empty text means "not set" |
| constant (`Premium`, `Courier`, …) | text equal to its name |
| `True`, `False` | true, false |

A condition holds when its value is "truthy": `true` for a boolean, non-empty text for text. A text fact on its own (`⟦IF delivery⟧`) therefore means "set".

### 9.2 Operators and precedence

| Precedence | Operator | Meaning | The viewer shows |
|---|---|---|---|
| 1 (weakest) | `or` | disjunction | "or" (Polish "lub") |
| 2 | `and` | conjunction | "and" ("i") |
| 3 | `not` | negation | "not" ("nie") |
| 4 | `==`, `!=` | equality, inequality (values of different kinds are different; never an error) | `=`, `≠` |
| 4 | `<`, `<=`, `>`, `>=` | order, **only between level values** from the settings file (in the examples `Basic` < `Standard` < `Premium`) | `<`, `≤`, `>`, `≥` |
| 4 | `in`, `not in` | membership in a list of constants | "in", "not in" ("w", "nie w") |

- `not plan == Basic` means `not (plan == Basic)`.
- Comparisons do not chain (`Basic < plan < Premium` is an error); use `and`.
- The order of levels is explicit (the order of the list in the settings), not alphabetical. An order comparison of other values is an error: statically IMD-403, during compilation IMD-604. Without levels in the settings every order comparison is IMD-403.
- All operands of `and` and `or` are evaluated (no short-circuit), so a missing fact is an error even when the result would already be decided.

### 9.3 Correct and wrong expressions

Correct (each line is one expression in canonical form):

```text itamd-expression expect=ok
plan >= Standard
plan == Standard or plan == Premium
express and not gift_wrap
express or gift_wrap or insurance
delivery == Courier
support in [Phone, Dedicated]
delivery not in [Pickup]
(express or insurance) and plan >= Standard
delivery
True
```

Wrong (IMD-401):

```text itamd-expression expect=IMD-401
plan = Premium
express && gift_wrap
express || gift_wrap
!express
plan ≥ Standard
Basic < plan < Premium
plan == "Premium"
plan == 3
café_menu
express und gift_wrap
express AND gift_wrap
support in [Phone, plan]
(express or gift_wrap
```

Static checks with a fact vocabulary and settings:

```json itamd-vocabulary id=voc-expr settings=set-levels
{
  "standard": "ITA-MD 1.2",
  "facts": {
    "plan": {"type": "level", "label": "plan"},
    "express": {"type": "boolean", "label": "express delivery"},
    "delivery": {"type": "enum", "values": ["Courier", "Pickup"], "label": "delivery method"}
  }
}
```

```markdown itamd id=not-in-vocabulary expect=IMD-402 vocabulary=voc-expr settings=set-levels
We wrap the order⟦IF gift_wrap⟧ as a gift⟦END⟧.
```

```markdown itamd id=order-outside-levels expect=IMD-403 vocabulary=voc-expr settings=set-levels
Delivery⟦IF plan == Premium and delivery >= Courier⟧ free of charge⟦END⟧.
```

```markdown itamd id=outside-domain expect=IMD-405 vocabulary=voc-expr settings=set-levels
Delivery⟦IF delivery == Premium⟧ free of charge⟦END⟧.
```

Without levels in the settings an order comparison has no meaning:

```markdown itamd id=order-no-levels expect=IMD-403
Phone support⟦IF plan >= Standard⟧ included⟦END⟧.
```

When the allowed constants are known (from the `constants` list in the settings, from the levels and from the values of the vocabulary's enum facts), the tool warns about a constant outside that set; usually it is a typo. Without that knowledge there is no warning.

```markdown itamd id=like-constant expect=IMD-404 settings=set-levels
Account manager⟦IF plan == Premuim⟧ included⟦END⟧.
```

---

## 10. The settings file `itamd.json`

### 10.1 Concept

The standard knows no domain: it has no built-in levels, facts or stub texts for any particular kind of document. What depends on the domain, your project describes in the **settings file** `itamd.json`:

- **stubs**: the sentence that remains after a stubbed block, and the text of a stubbed row's cell (13.2);
- **levels**: an ordered list of values and the fact that carries the configuration's level (order comparisons, `TABLE`);
- **constants**: the list of allowed constants (warning IMD-404).

Every key is optional. Without the file the defaults apply (10.5).

### 10.2 Location

Tools look for `itamd.json` the same way as for the fact vocabulary: from the document's folder upward; the **first** file found applies. It usually sits next to the vocabulary, in your project's source folder.

### 10.3 Keys

You can write the keys in English or in Polish; they are equivalent.

| Key (English) | Key (Polish) | Value | Meaning |
|---|---|---|---|
| `standard` | `standard` | `"ITA-MD MAJOR.MINOR"` | your project's standard version |
| `stubs` | `zaślepki` | object | the stub texts |
| `stubs.block` | `zaślepki.blok` | text | the sentence of a block stub |
| `stubs.cell` | `zaślepki.komórka` | text | the text of a stubbed row's cell |
| `levels` | `poziomy` | object | the configuration levels |
| `levels.fact` | `poziomy.fakt` | fact name | the fact from which `TABLE · columns: level` reads the configuration's level |
| `levels.values` | `poziomy.wartości` | list of constants | the levels from the lowest to the highest |
| `constants` | `stałe` | list of constants | allowed constants besides the levels and the enum fact values |

Level values and constants are constants in the sense of 5.3 (they start with an uppercase letter). The level fact name is a fact name (it starts with a lowercase letter).

The settings of this handbook's examples (levels and constants, no stubs, so the stubs are the defaults):

```json itamd-settings id=set-levels
{
  "standard": "ITA-MD 1.2",
  "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]},
  "constants": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

The same settings with your own stub texts:

```json itamd-settings id=set-full
{
  "standard": "ITA-MD 1.2",
  "stubs": {"block": "Not available in your plan.", "cell": "not available"},
  "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]},
  "constants": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

Polish keys mean the same:

```json itamd-settings id=set-full-pl
{
  "standard": "ITA-MD 1.2",
  "zaślepki": {"blok": "Not available in your plan.", "komórka": "not available"},
  "poziomy": {"fakt": "plan", "wartości": ["Basic", "Standard", "Premium"]},
  "stałe": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

### 10.4 Levels and constants

- **Levels** order the values of one fact (in the examples `plan`: `Basic` < `Standard` < `Premium`). The comparisons `<`, `<=`, `>`, `>=` are allowed only between level values (9.2). A fact of type `level`/`poziom` in the vocabulary takes only these values.
- Without defined levels: an order comparison is IMD-403 (the message says the levels are not defined in `itamd.json`), the `TABLE` directive is IMD-308, and a fact of type `level`/`poziom` in the vocabulary is IMD-501.
- **Constants**: the `constants`/`stałe` list together with the level values and the values of the vocabulary's enum facts forms the set of known constants. A constant outside that set gives warning IMD-404. When none of this is known, there is no warning.

### 10.5 Without a settings file

| Setting | Default |
|---|---|
| block stub | in the language of the keyword of the directive that stubs: `Not applicable.` (English) or `Nie dotyczy.` (Polish) |
| cell stub | `not applicable` (English) or `nie dotyczy` (Polish) |
| levels | none: order comparisons and `TABLE` are errors (10.4) |
| constants | none: no IMD-404 warnings |

Stubs set in the settings replace the default texts in both languages (example in 4.3).

### 10.6 Invalid settings file

A file that is not valid JSON or has a value of the wrong kind gives error IMD-507. The compiler stops (fail closed, chapter 15), as with an invalid vocabulary.

```json itamd-settings id=set-bad-json expect=IMD-507
{"stubs": {"block": "Not applicable.",}}
```

```json itamd-settings id=set-bad-type expect=IMD-507
{"levels": {"fact": "plan", "values": "Basic, Standard, Premium"}}
```

---

## 11. Fact vocabulary and fact sets

### 11.1 Concept

A **fact** is a named value that describes a configuration (for example `plan`, `express`). The set of facts is **closed** and belongs to the **project** that writes sources with directives. The standard defines no fact; the level fact is named in the settings file (10.3).

Adding, changing or removing a fact is a change of your **project's vocabulary**, not of the standard. You change the vocabulary first, then the sources.

### 11.2 The vocabulary file

Your project declares the vocabulary in a file **`itamd-vocabulary.json`** or **`itamd-slownik.json`** in the source folder or in any parent folder. Tools look for it from the document's folder upward; the **first** folder with a vocabulary applies. One folder SHOULD hold one vocabulary; when it holds both, `itamd-slownik.json` applies. The vocabulary:

- declares the standard version (`standard`), so it is also your project's version declaration (2.3);
- lets tools check every fact in a source (IMD-402) and every constant compared with a fact (IMD-403, IMD-405);
- lets tools check a fact set before compilation (IMD-503…505);
- gives viewers short labels that replace identifiers in decorations, and descriptions for tooltips.

You can write the keys in English or in Polish; they are equivalent:

| Key (English) | Key (Polish) | Required | Meaning |
|---|---|---|---|
| `standard` | `standard` | yes | `"ITA-MD MAJOR.MINOR"`, for example `"ITA-MD 1.2"` |
| `name` | `nazwa` | no | the vocabulary's name in messages |
| `description` | `opis` | no | a description of the vocabulary |
| `facts` | `fakty` | yes | object: fact name → definition |
| `facts.*.type` | `fakty.*.typ` | yes | `boolean`, `level`, `enum` = `logiczny`, `poziom`, `wyliczeniowy` |
| `facts.*.values` | `fakty.*.wartości` | for type enum | a non-empty list of constants (for example `["Courier", "Pickup"]`); forbidden for other types |
| `facts.*.label` | `fakty.*.etykieta` | no | a short name for the reader, for example `"delivery method"` |
| `facts.*.description` | `fakty.*.opis` | no | what the fact means and where its value comes from |

| Type | Value in a fact set |
|---|---|
| `boolean` / `logiczny` | `true` or `false` |
| `level` / `poziom` | one of the level values from the settings (10.3); the only type with an order |
| `enum` / `wyliczeniowy` | one of the `values`, or `""` (not set) |

A fact name is a fact identifier (5.3): it starts with a lowercase letter or `_`, followed by Latin letters without diacritics, digits and `_`. It cannot be an expression word. An unknown key is error IMD-501; exception: keys of a vocabulary that declares a newer MINOR version than the tool supports are ignored (forward compatibility within the major version).

```json itamd-vocabulary id=voc-example settings=set-levels
{
  "standard": "ITA-MD 1.2",
  "name": "service catalogue (excerpt)",
  "facts": {
    "plan": {"type": "level", "label": "plan", "description": "Service plan: Basic, Standard or Premium"},
    "express": {"type": "boolean", "label": "express delivery"},
    "delivery": {"type": "enum", "values": ["Courier", "Pickup"], "label": "delivery method"}
  }
}
```

The same vocabulary with Polish keys:

```json itamd-vocabulary id=voc-example-pl settings=set-levels
{
  "standard": "ITA-MD 1.2",
  "nazwa": "service catalogue (excerpt)",
  "fakty": {
    "plan": {"typ": "poziom", "etykieta": "plan", "opis": "Service plan: Basic, Standard or Premium"},
    "express": {"typ": "logiczny", "etykieta": "express delivery"},
    "delivery": {"typ": "wyliczeniowy", "wartości": ["Courier", "Pickup"], "etykieta": "delivery method"}
  }
}
```

Wrong vocabularies:

```json itamd-vocabulary id=voc-bad expect=IMD-501
{
  "standard": "ITA-MD 1.2",
  "facts": {
    "Express": {"type": "boolean"},
    "café_delivery": {"type": "boolean"},
    "delivery": {"type": "enum"}
  }
}
```

```json itamd-vocabulary id=voc-other-version expect=IMD-502
{"standard": "ITA-MD 2.0", "facts": {}}
```

### 11.3 Fact set (fact file, profile)

A **fact set** describes one configuration: a JSON object with the values of the facts. It can be the facts object itself, or an object whose facts are in the field `facts` (or `fakty`). Values: `true`/`false` (boolean facts), text (level, enum), `null` (empty text, "not set"). Numbers, lists and objects are error IMD-505. Invalid JSON is IMD-506. In the md-files tools a fact set is also called a **profile** ("Preview for profile…", `--itamd-profile`).

```json itamd-facts id=f-example
{"plan": "Standard", "express": true, "delivery": "Courier"}
```

```json itamd-facts id=f-bad-json expect=IMD-506
{"plan": "Standard",}
```

With a vocabulary, the compiler checks the fact set before evaluation: every fact of the vocabulary is present (IMD-503), there are no facts outside the vocabulary (IMD-504), every value has the right type (IMD-505).

```json itamd-facts id=f-incomplete
{"plan": "Standard", "express": "yes", "color": true}
```

```text itamd-compile-error source=block facts=f-incomplete vocabulary=voc-example settings=set-levels
IMD-503 (error): fact “delivery” is missing from the fact set
IMD-504 (error): fact “color” does not belong to the vocabulary “service catalogue (excerpt)”
IMD-505 (error): fact “express” (type boolean) has the value "yes"; expected: true or false
```

### 11.4 The level fact

The directive `TABLE · columns: level` reads the configuration's level from the fact named in the settings (`levels.fact`, in the examples `plan`). A project that uses `TABLE` MUST have levels with a fact in its settings, and that fact of type `level`/`poziom` in its vocabulary.

---

## 12. Anchors and links

### 12.1 Unit anchor

An **anchor** gives a unit (a heading, a list item, a paragraph, a table row) a stable identifier that links can point to. Form: `{#id}` **at the start of the block's text**, after the block markers (`##` of a heading, `1.` of a list item, the start of a paragraph, the start of a row's first cell, also after a row directive), with **one space** after `}`.

- `id`: lowercase Latin letters and digits, parts separated by a single `-`, starting with a letter: `returns`, `free-return`, `item-3a`.
- An anchor appears only once in the source (IMD-801). The one exception: **mutually exclusive branches of one block** (`IF … ELSE IF … ELSE`, also blocks nested in them) may give their units the same anchor, because a deliverable keeps only one of the branches; so links to the unit work in every configuration (example in 12.3). Two separate blocks are not exclusive, even when their conditions never hold together.
- You put an anchor only on a unit that at least one link points to (an authoring rule; tools do not check it, because the link may stand in another part of a composed document).
- The identifier scheme is your project's convention, not part of the standard. Example: a part prefix and the unit's numbers, `terms-5-2` for item 2 of section 5 of the part `terms`; a row of a table by its position, `prices-3a`.

### 12.2 Internal link

A **link** `[text](#id)` points to an anchor in the same document, or in another part of a composed document (your project's tool joins the parts). A link to a unit that can be stubbed is gated by the same condition as the unit (authoring rule 3). An **external link** is `[text](https://…)`, an absolute address of an official source. A link does not stand inside a directive expression `⟦…⟧`; it may stand in conditional text.

### 12.3 Compilation and display

- The compiler leaves anchors and links **unchanged**; the deliverable has them in the same place.
- **A stub carries no anchor**: with `stub: number` or `stub: title` the stub line keeps the designation (and the title) without `{#id}`, because a unit its directive removed is no link target. A link to that unit is then printed as plain text (next point). With `stub: none` the unit and its anchor disappear.
- The viewer and the HTML export (mdread, md2html) remove `{#id} ` from the text and give the element (the heading, the paragraph, the list item, the table row) `id="id"`. In an ITA-MD source (a document with at least one anchor or directive), a link `[text](#id)` to an anchor that is not in the document (a stubbed unit, a unit removed with `stub: none`, a unit in another part) is printed as plain text, without a link and without an error: a tool that sees one file cannot tell a link into another part from a dead link; a dead link (a target missing from the whole composed document) is checked by your project's tool that joins the parts. Links to `#` alone and to ids written in HTML stay links. Other documents keep their `#section` links unchanged, so an ordinary table of contents stays clickable.
- The Word export removes anchors; internal links become plain text, external links stay (clickable internal links and Word bookmarks: a later version of md-files).
- **Plain text** (`plain`): first every anchor `{#id} ` is removed, then every ITA-MD link is replaced by its text. An ITA-MD link has the target `#id` or `https://…` and a text without square brackets (it may hold `**…**`); any other link (for example to a file) stays as written. Tools compare content in this form, so adding an anchor or a link is not a change of content (`md_core::itamd::plain`; the patterns are those of the reference implementation, so both give the same text byte for byte).

```markdown itamd id=anchors expect=ok
## {#returns} 5. Returns

1. {#return-period} **Period.** You can return an order within 30 days.

> 🔀 ⟦IF plan == Premium · stub: none⟧

2. {#free-return} **Free return.** In the Premium plan a return is free of charge.
> 🔀 ⟦END⟧


The return period starts on the day of delivery ([item 1](#return-period))⟦IF plan == Premium⟧; the return is free of charge ([item 2](#free-return))⟦END⟧.
```

```markdown itamd-output source=anchors facts=f-basic
## {#returns} 5. Returns

1. {#return-period} **Period.** You can return an order within 30 days.

The return period starts on the day of delivery ([item 1](#return-period)).
```

```markdown itamd-output source=anchors facts=f-premium
## {#returns} 5. Returns

1. {#return-period} **Period.** You can return an order within 30 days.

2. {#free-return} **Free return.** In the Premium plan a return is free of charge.

The return period starts on the day of delivery ([item 1](#return-period)); the return is free of charge ([item 2](#free-return)).
```

A stub carries no anchor. The deliverable keeps the link in its text, and a viewer prints it as plain text, because its target is gone:

```markdown itamd id=anchor-stub expect=ok
> 🔀 ⟦IF express · stub: title⟧

4. {#express} **Express delivery.** We ship the parcel on the day of the order.
> 🔀 ⟦END⟧


See [express delivery](#express).
```

```markdown itamd-output source=anchor-stub facts=f-standard
4. **Express delivery.** Not applicable.

See [express delivery](#express).
```

A repeated anchor:

```markdown itamd id=anchor-twice expect=IMD-801
## {#returns} 5. Returns

## {#returns} 6. Complaints
```

Alternative branches of one block may share an anchor: the deliverable keeps one of them, so the link works in every configuration:

```markdown itamd id=anchor-branches expect=ok
> 🔀 ⟦IF express⟧

4. {#delivery} **Express delivery.** Same day.
> 🔀 ⟦ELSE⟧

4. {#delivery} **Delivery.** Within five business days.
> 🔀 ⟦END⟧


See [delivery](#delivery).
```

```markdown itamd-output source=anchor-branches facts=f-standard
4. {#delivery} **Delivery.** Within five business days.

See [delivery](#delivery).
```

Two separate blocks are not exclusive, even when their conditions never hold together:

```markdown itamd id=anchor-blocks expect=IMD-801
> 🔀 ⟦IF express⟧

4. {#delivery} **Express delivery.** Same day.
> 🔀 ⟦END⟧

> 🔀 ⟦IF plan == Basic⟧

4. {#delivery} **Delivery.** Within five business days.
> 🔀 ⟦END⟧
```

---

## 13. Compilation semantics

### 13.1 Blocks

For every block, from the start of the document, the compiler evaluates the conditions of the `IF` and `ELSE IF` branches in turn and takes the **first true one**. When none is true, it takes the `ELSE` branch. When there is none, it inserts a **stub** (13.2). Blocks nested in the chosen branch are compiled the same way; branches not chosen are not evaluated.

The line of every block directive disappears **together with one blank line after it** (4.8).

### 13.2 Stubs

The stub texts:

| Where | With settings | Without settings, English directive | Without settings, Polish directive |
|---|---|---|---|
| block (paragraph) | `stubs.block` / `zaślepki.blok` | `Not applicable.` | `Nie dotyczy.` |
| table cell | `stubs.cell` / `zaślepki.komórka` | `not applicable` | `nie dotyczy` |

The language is decided by the directive that stubs: for a block its `IF`/`JEŻELI`, for a row its `ROW`/`WIERSZ`.

The content of a block stub depends on **the block's first line**: the first non-blank line of the first branch (if the branch starts with a nested block, the first line of its first branch), after removing directives. The compiler looks for a **unit designation** in it:

- a **heading** `#`…`######`, and in its text a designation: optionally `§` (with or without a space), an optional uppercase letter, digits, an optional lowercase letter, optionally `.digits`, an optional dot, then a space or the end. Examples: `A4.`, `§ 1a.`, `4.`, `5.1`, `B16.3.`;
- a **list item**: indent, then `6.`, `1a.`, `a.` or `1)`, then a space.

| `stub:` | first line | result |
|---|---|---|
| `number` (default) | `## A4. Express delivery` | `## A4.`, a blank line, the stub sentence |
| `number` | `6. **Title.** text…` | `6. ` and the stub sentence |
| `title` | `### 2a. Monthly report` | the whole heading, a blank line, the stub sentence |
| `title` | `6. **Title.** text…` | `6. **Title.** ` and the stub sentence (the bold label at the start of the item) |
| `none` | any | nothing |

A heading without a designation (for example `## Summary table`) stays whole also with `number`. A block with stub `number` or `title` whose first line is neither a heading nor a list item is error IMD-602.

```markdown itamd id=stubs expect=ok settings=set-levels
> 🔀 ⟦IF express⟧

## A4. Express delivery

Parcels ordered before noon leave the same day.
> 🔀 ⟦END⟧


> 🔀 ⟦IF plan >= Standard · stub: title⟧

### 2a. Monthly report

1. The report covers all orders of the month.
> 🔀 ⟦END⟧


> 🔀 ⟦IF gift_wrap · stub: title⟧

7. **Gift wrapping.** We wrap your order in decorative paper.
> 🔀 ⟦END⟧


> 🔀 ⟦IF gift_wrap · stub: none⟧

Gift wrapping is charged under item 5.1 of the price list.
> 🔀 ⟦END⟧
```

```json itamd-facts id=f-stubs
{"express": false, "plan": "Basic", "gift_wrap": false}
```

Without stubs in the settings (default texts, English directives):

```markdown itamd-output source=stubs facts=f-stubs settings=set-levels
## A4.

Not applicable.

### 2a. Monthly report

Not applicable.

7. **Gift wrapping.** Not applicable.
```

With stubs from the settings:

```markdown itamd-output source=stubs facts=f-stubs settings=set-full
## A4.

Not available in your plan.

### 2a. Monthly report

Not available in your plan.

7. **Gift wrapping.** Not available in your plan.
```

**One unit per stubbed block.** A branch of a block with stub `number` or `title` that does not start with a heading may contain only one line that is a heading or a list item at the block's level (deeper indented items do not count). Otherwise the stub would replace several units with one designation, and the numbering would disappear (IMD-601).

```markdown itamd id=two-units expect=IMD-601
> 🔀 ⟦IF gift_wrap⟧

6. **Gift wrapping.** We wrap your order in decorative paper.
7. **Greeting card.** We add a card with your wishes.
> 🔀 ⟦END⟧
```

### 13.3 Rows

- Condition true: the row stays; the directive disappears together with the whitespace after it, and the sequence `|  ` (a bar and two spaces) becomes `| `.
- Condition false, no option or `stub: none`: the row disappears.
- `stub: number`: the first cell stays; the second holds the cell stub; the other cells are empty.
- `stub: title`: the first two cells stay (when the table has more than two); the third holds the cell stub; the other cells are empty.

Example in 6.3.

### 13.4 Level tables

For a table under `⟦TABLE · columns: level⟧` the compiler:

1. removes the directive line and all blank lines between it and the table;
2. keeps the columns: the first (always), every column whose header holds no level value, and the column of the level equal to the level fact from the settings;
3. removes the data rows in which the cell of the configuration's level is empty: `—`, `–` or `-`, optionally with a note in brackets, for example `— (none)`;
4. writes the table in the form `| a | b |`.

Example in 6.4.

### 13.5 Inline directives

The compiler reads a line from the left, with a stack of open conditions. Text goes to the output only when **all** open conditions above it are true in their current branches. `ELSE IF` is evaluated only when no earlier branch of the group was chosen. The text between directives passes **exactly** (with its spaces), so you put spaces and punctuation inside the branches so that every version of the sentence is correct (authoring rule 2).

### 13.6 Clean-up

After the passes the compiler tidies the text (outside code blocks):

1. a `---` line separated from the previous `---` line only by blank lines (at least one) disappears together with those blank lines, so removed sections do not leave a stack of horizontal rules;
2. runs of blank lines become one blank line;
3. whitespace at the start and end of the text and trailing `---` lines disappear;
4. the text ends with exactly one newline.

### 13.7 Layout guarantee

Because a directive line disappears together with one blank line, and the clean-up merges runs of blank lines, the deliverable has the layout that a source written directly for that configuration would have. A migration from another notation of conditions (20.3) can rely on this: the deliverables before and after the migration should be byte-identical.

---

## 14. Pass order and its consequences

The compiler runs the passes **in this order**:

1. **blocks** (13.1, 13.2);
2. **rows** (13.3);
3. **level tables** (13.4);
4. **inline directives** (13.5);
5. **clean-up** (13.6).

Consequences:

- A row, an inline directive or a table inside a false block disappears with the block and **is not evaluated**. A fact used only there needs no value (unless the compiler checks the fact set against a vocabulary, which requires all facts anyway).
- A row condition is evaluated before the inline directives of that row. When the row disappears, its inline directives are not evaluated.
- A level table is trimmed before the inline pass, so inline directives in removed columns are not evaluated.
- Stubs are created in the first pass and contain no directives.
- The clean-up works on the text after all passes, so removing several adjacent sections leaves no gaps.

```markdown itamd id=order expect=ok
> 🔀 ⟦IF express⟧

## 4. Express delivery: prices

| Zone | Fee |
|---|---|
| ⟦ROW insurance⟧City with insurance | €7 |
> 🔀 ⟦END⟧


End of the price list.
```

```json itamd-facts id=f-no-express
{"express": false}
```

The fact `insurance` is not needed, because the block is false and its row is not evaluated:

```markdown itamd-output source=order facts=f-no-express
## 4.

Not applicable.

End of the price list.
```

```json itamd-facts id=f-express
{"express": true}
```

When the block is true, the row is evaluated and the missing fact stops compilation:

```text itamd-compile-error source=order facts=f-express
line 7: IMD-503 (error): expression “insurance” reads fact “insurance”, which the fact set does not have
```

---

## 15. Compiler behaviour: fail closed

The compiler stops at the first stage that finds an error and **produces no deliverable**:

1. **Checking the settings and the vocabulary.** An invalid settings file (IMD-507) or vocabulary (IMD-501, IMD-502) stops compilation.
2. **Checking the source.** The full check (chapters 4–9, 12, 13.2). Every error (not a warning) stops compilation.
3. **Checking the fact set** against the vocabulary, when a vocabulary is available: IMD-503, IMD-504, IMD-505.
4. **Evaluation.** A missing fact (IMD-503) or an order comparison of values that are not level values (IMD-604) stops compilation.
5. **Checking the result.** If a bracket `⟦`/`⟧` or a `> 🔀` line remains in the deliverable (outside code), the compiler rejects the result (IMD-603). In a correct implementation this does not happen; the check protects against a bug of the compiler itself.

Warnings (IMD-005, IMD-106, IMD-307, IMD-404) do not stop compilation, but the compiler reports them.

The compiler reports **all** errors found at a stage, with the code and the source line number. The result is deterministic and has LF line endings.

```markdown itamd id=comparison expect=ok settings=set-levels
Delivery⟦IF delivery > plan⟧ with priority⟦END⟧.
```

```json itamd-facts id=f-comparison
{"delivery": "Courier", "plan": "Premium"}
```

```text itamd-compile-error source=comparison facts=f-comparison settings=set-levels
line 1: IMD-604 (error): expression “delivery > plan” compares the order of the values “Courier” and “Premium”; order is defined only between the levels: Basic, Standard, Premium
```

```text itamd-compile-error source=block-no-end facts=f-standard
line 1: IMD-101 (error): ⟦IF⟧ without ⟦END⟧: the block is not closed before the end of the file
```

**Project-specific processing.** A compiler MAY be part of a project's generator that cuts out a part of the document before compilation (for example the body without the header and the change history) and runs its own steps afterwards (for example removing hints for editors). Such steps are outside the standard and MUST NOT change the meaning of the directives. The `md-core` library offers the passes without the clean-up (`itamd::project`) and the clean-up separately (`itamd::cleanup`), so that your project can insert its steps between them; the whole is `itamd::compile`.

---

## 16. Error catalogue

Codes have the form `IMD-nnn`; the hundreds digit is the category. **Severity**: an *error* makes a source non-conforming and stops the compiler; a *warning* points at a non-canonical form or a likely mistake. Tools write messages in the interface language (in English: `line 12: IMD-101 (error): …`, in Polish: `linia 12: IMD-101 (błąd): …`).

| Code | Severity | Description | Example | How to fix |
|---|---|---|---|---|
| IMD-001 | error | Unclosed directive: no closing bracket on the same line | 6.5 | close the bracket on the same line |
| IMD-002 | error | Unknown keyword after the opening bracket | 4.3, 6.5 | uppercase letters: `IF`, or Polish with Polish characters: `JEŻELI` |
| IMD-003 | error | Stray closing bracket | 6.5 | remove the bracket or put it in a code span |
| IMD-004 | error | Invalid block directive line | 4.7 | `> 🔀 ⟦…⟧`: one space, emoji without U+FE0F, nothing after the directive |
| IMD-005 | warning | Non-canonical spelling of a directive | 4.6 | rewrite it in the form given in the message |
| IMD-006 | error | Unknown option | 6.5 | options: `stub`/`zaślepka`, `columns`/`kolumny` |
| IMD-007 | error | Unknown option value | 6.5 | `number`, `title`, `none` / `numer`, `tytuł`, `brak`; `level` / `poziom` |
| IMD-008 | error | Option not allowed here | 6.2, 6.5 | a stub only on a block `IF`/`JEŻELI` and on `ROW`/`WIERSZ` |
| IMD-009 | error | Repeated option | 6.5 | keep one |
| IMD-010 | error | Missing expression | 6.3, 6.5 | add the condition |
| IMD-011 | error | Superfluous expression | 6.5 | `ELSE`, `END`, `TABLE` (and the Polish equivalents) take no expression |
| IMD-101 | error | IF without END (block) | 6.1 | add `> 🔀 ⟦END⟧` |
| IMD-102 | error | END without IF (block) | 6.1 | remove it or add the start of the block |
| IMD-103 | error | ELSE IF or ELSE outside a block | 6.1 | a branch belongs to an `IF` block |
| IMD-104 | error | Branch after ELSE (block) | 6.1 | `ELSE` is the last branch |
| IMD-105 | error | No blank line after a block directive | 4.8 | insert a blank line |
| IMD-106 | warning | Different indentation of the lines of one block | 6.1 | the same indent for `IF`, the branches and `END` |
| IMD-201 | error | Inline IF without END on the same line | 6.2 | close it on the same line or use a block |
| IMD-202 | error | Inline END without IF | 6.2 | remove it or add `⟦IF …⟧` before it |
| IMD-203 | error | Inline ELSE IF or ELSE without IF | 6.2 | a branch follows `⟦IF …⟧` on the same line |
| IMD-204 | error | Branch after ELSE (inline) | 6.2 | `ELSE` is the last branch |
| IMD-205 | error | Inline directive crosses a table cell boundary | 6.2 | the whole group in one cell |
| IMD-301 | error | ROW not at the start of the first cell of a table row | 6.3 | `\| ⟦ROW …⟧text \| …` |
| IMD-302 | error | More than one ROW directive in a row | 6.3 | combine the conditions: `a and b` |
| IMD-303 | error | TABLE outside a block line | 6.4 | `> 🔀 ⟦TABLE · columns: level⟧` on a line of its own |
| IMD-304 | error | No table after a TABLE directive | 6.4 | the directive stands right before the table |
| IMD-305 | error | TABLE without the option “columns: level” | 6.4 | add the option |
| IMD-306 | error | ROW on a block line | 6.3 | move it to the first cell of the row |
| IMD-307 | warning | The table under a TABLE directive has no level columns | 6.4 | name the levels in the header or remove the directive |
| IMD-308 | error | TABLE without defined levels | 6.4 | define the levels in `itamd.json` (10.3) |
| IMD-401 | error | Expression syntax error | 9.3 | grammar 5.3 |
| IMD-402 | error | Identifier outside the fact vocabulary | 9.3 | fix the name or add the fact to the vocabulary |
| IMD-403 | error | Order comparison outside levels | 9.3 | `in [Standard, Premium]` instead of comparing values that are not levels; define the levels in `itamd.json` |
| IMD-404 | warning | Identifier resembles a constant outside the range | 9.3 | fix the typo or add the constant to `constants`/`stałe` |
| IMD-405 | error | Value outside the domain of the fact | 9.3 | compare with the constants in the fact's `values` |
| IMD-501 | error | Invalid fact vocabulary file | 11.2 | fix the JSON and the fields |
| IMD-502 | error | Vocabulary for another major version of the standard | 11.2 | a tool for that version, or migration |
| IMD-503 | error | Fact missing from the fact set | 11.3, 14 | complete the fact set |
| IMD-504 | error | Fact outside the vocabulary in the fact set | 11.3 | remove the fact or add it to the vocabulary |
| IMD-505 | error | Fact value does not match its type | 11.3 | a value of the type (11.2) |
| IMD-506 | error | Invalid fact set file | 11.3 | fix the JSON |
| IMD-507 | error | Invalid settings file | 10.6 | fix the JSON and the fields (10.3) |
| IMD-601 | error | A stubbed block covers more than one unit | 13.2 | split it into blocks of one unit each |
| IMD-602 | error | A stubbed block without a unit designation | 8, 13.2 | `stub: none`, or start the block with a unit |
| IMD-603 | error | Directive left over after compilation | 15 | a compiler bug: report it |
| IMD-604 | error | Order comparison of values that are not levels | 15 | compare the order of level values only |
| IMD-701 | error | Leftover provisional marker in an HTML comment | 20.3 | rewrite `<!-- @if … -->` as an ITA-MD directive |
| IMD-801 | error | Repeated anchor | 12.1 | give the units different anchors |

The message of every diagnostic holds the source line number (for file errors: the file name) and a description of the particular case, for example `line 12: IMD-101 (error): ⟦IF⟧ without ⟦END⟧: the block is not closed before the end of the file`.

---

## 17. Authoring rules

1. **One editorial unit per stubbed block.** A clause, an item or a position: each in a block of its own (IMD-601). Otherwise the stub takes away the numbering of several units.
2. **Every branch of an inline directive leaves a correct sentence.** Spaces and commas go **inside** the branch:

   ```markdown itamd id=rule-sentence expect=ok
   We accept returns under the terms of service⟦IF plan == Premium⟧, free of charge⟦END⟧.
   ```

   In both deliverables the sentence is correct: "…under the terms of service." and "…under the terms of service, free of charge.". The form `service ⟦IF plan == Premium⟧free of charge⟦END⟧.` would leave a space before the full stop.
3. **Never refer to a unit that can be stubbed without gating the reference.** If item 5.2 of the price list exists only with the fact `insurance`, the reference to it also stands under `insurance` (the same for a link `[…](#id)`, chapter 12):

   ```markdown itamd id=rule-reference expect=ok
   g. we send the parcel by courier⟦IF insurance⟧ with insurance (price list item 5.2)⟦END⟧.
   ```

4. **Gate only on a fact of the configuration.** Never on an amount, a date or a value that can change while the document is in force.
5. **Text that applies to every configuration has no directives** (for example contact details, general provisions).
6. **After `⟦END⟧` right under the content, write two blank lines** when a blank line should remain after the block (4.8).
7. **Choosing the stub.** A numbered unit: `number` (default), so the numbering of the deliverable is stable. A unit the customer can buy later: `title`, so it is clear what it is about. An unnumbered fragment: `none`.
8. **Directives are metadata.** Changing a directive does not change the wording; changing the wording is a change of the document's content. Your project's tools may compute a fingerprint of the content without directives (and without anchors, 12.3).
9. **Vocabulary and settings first.** You add a new fact to the vocabulary, and a new level or constant to the settings, before it appears in a source.
10. **Canonical form.** Write directives in canonical form (4.6), so that differences between versions of your documents are only differences of content and conditions.
11. **🔀 only for directives.** Working notes use other emoji (📝, 📋, 🟢…).
12. **The condition on its own line before the heading**, not in the heading: `> 🔀 ⟦IF …⟧` above `## A3.`, not `## A3.⟦IF …⟧`. Then the stub keeps the designation.
13. **One keyword language per document.** Both languages are equivalent, but one language is easier to read, and the default stubs have one wording.
14. **Anchors are stable.** You do not change an anchor once given, because links point to it, also from other documents.

---

## 18. Reading sources in mdread

mdread shows a source with ITA-MD directives as **a document with decorated conditions**. All branches are visible; nothing is hidden or evaluated. The interface texts follow the system language (Polish on a Polish system, English on any other; `MDFILES_LANG=pl|en` forces the language); below are the English names with the Polish ones in parentheses.

![The service catalogue example in mdread: conditions visible](images/mdread-source.png)

**The bar at the top of the page** (sticky while scrolling):

- `ITA-MD 1.2`: the document is a source with directives;
- **Conditions: show / hide** (Warunki: pokaż / ukryj): turns the decorations on and off. When hidden, you see the plain text of all branches, without frames and chips. mdread remembers the choice between runs;
- counters: blocks, inline directives, rows, tables;
- `vocabulary: …` (słownik): the name of the fact vocabulary that gives the labels (the tooltip shows the file path);
- `errors: N`, `warnings: N` (błędy, ostrzeżenia): a jump to the list of diagnostics;
- **Preview for profile…** (Podgląd dla profilu…): choose a fact file (JSON) and see the deliverable compiled for that configuration.

**Decorations:**

| Source element | Appearance |
|---|---|
| block `IF` branch | a frame with a blue bar on the left and a chip "**IF** plan ≥ Standard" |
| `ELSE IF` branch | a frame with a violet bar |
| `ELSE` branch | a frame with an amber bar |
| block stub | a badge "stub: number"; italic "(default)" when the option is not given |
| inline directive | a small chip before the fragment, the fragment tinted in the branch colour, a `⟧` sign at the end |
| row directive | a green chip "**ROW** …" in the first cell and a green row background |
| table directive | a chip "**TABLE** columns: level" above the table |
| error in a directive | a red chip with the source text; the tooltip gives the code and the description |

The chips show the keywords in the interface language, whatever the language of the source: the directive `⟦JEŻELI express⟧` has the chip "**IF** express delivery" in the English interface. Operators are translated (in the Polish interface `and` → "i", `or` → "lub", `not` → "nie", `in` → "w"), symbols are shown as `≥`, `≤`, `=`, `≠`, and facts have the labels from the vocabulary (without a vocabulary: the identifiers). A chip's tooltip shows the directive as written in the source, the line number and the descriptions of the facts from the vocabulary.

**The list of diagnostics** above the document lists every problem with its catalogue code and line number.

**Conditions: hide** gives a view of the text without decorations, useful for continuous reading:

![The same document with conditions hidden](images/mdread-hidden.png)

**Preview for profile…** compiles the source for the chosen fact file (chapter 11.3), with the settings and the vocabulary found from the document's folder upward, and shows the deliverable. Stubs are greyed out, and the bar shows the fact file, the number of stubs and the buttons **Show source** (Pokaż źródło) and **Change profile…** (Zmień profil…). The chosen profile applies to the next documents you open until you return to the source, so you can browse a whole set of documents for one configuration. When compilation fails, the bar says "preview not possible" (podgląd niemożliwy) and the list of diagnostics gives the cause. You can also open the preview directly: `mdread --itamd-profile facts.json document.md`.

![The deliverable preview for the Premium plan](images/mdread-preview.png)

Anchors `{#id} ` are not visible in the text; links to them work, and a link to an anchor that is not there (for example in a preview with a stubbed unit) is plain text (12.3).

The decorations have light and dark variants (following mdread's theme) and a contrast readable under WCAG AA. They use no external resources. Live reload works as for every document: after you save the source, the view updates by itself.

---

## 19. md2html and md2docx

| Tool and options | What it does with directives | Warning |
|---|---|---|
| `md2html file.md` | shows the source with decorations, like mdread (HTML export of the source view) | — |
| `md2html --strip-notes file.md` | removes notes and directives, keeps the text of all branches | yes |
| `md2html --itamd-profile facts.json file.md` | compiles; stubs greyed out | — |
| `md2docx file.md` | removes notes and directives, keeps the text of all branches | yes |
| `md2docx --keep-notes file.md` | passes the source on unchanged (directives stay as text) | yes |
| `md2docx --final file.md` | **refuses** when the source has uncompiled directives | yes |
| `md2docx --itamd-profile facts.json file.md` | compiles, then removes notes | — |

The warning (in the interface language) says that the file contains ITA-MD 1.2 directives, so it is a source, not a deliverable (3.2).

All tools look for the settings `itamd.json` and the vocabulary (`itamd-vocabulary.json` or `itamd-slownik.json`) from the document's folder upward. With `--itamd-profile`, every ITA-MD error (of the settings, the source, the vocabulary, the fact set, the evaluation) stops the conversion and nothing is written. Anchors and links: chapter 12.3.

---

## 20. Migration

### 20.1 From ITA-MD 1.0 and 1.1 to 1.2

Polish keywords work unchanged, and vocabularies and settings with `"ITA-MD 1.0"` and `"ITA-MD 1.1"` are accepted. In 1.2, however, everything that depended on a domain left the tools' code, so your project declares it in the settings file:

| What | ITA-MD 1.0 and 1.1 | ITA-MD 1.2 | What to do |
|---|---|---|---|
| Constants | a fixed list built into the standard | every identifier that starts with an uppercase letter | nothing; for IMD-404 warnings list the constants in `constants`/`stałe` |
| Levels and their order | built in, with a built-in level fact | from the settings file | write the levels (from the lowest) and the level fact into `levels`/`poziomy` |
| Stub texts | one sentence built into the standard | the default `Nie dotyczy.` / `nie dotyczy` (Polish keywords) or from the settings | if your documents use another sentence, write it into `stubs`/`zaślepki` |
| Fact names | any identifier that was not a constant | an identifier that starts with a lowercase letter or `_` | rename a fact whose name starts with an uppercase letter in the vocabulary, the sources and the fact sets |

Check: compile every source for the same fact sets before and after the change; the deliverables should be byte-identical.

### 20.2 English keywords

You move a source to English keywords by replacing the keywords and options according to the tables in 4.3 and 4.5. The expressions do not change. Without stubs in the settings, the default stub texts change (to `Not applicable.` / `not applicable`); with stubs in the settings, the deliverables are byte-identical.

### 20.3 From markers in HTML comments

Before ITA-MD 1.0, markers in HTML comments were used for a short time. They were withdrawn because a source is meant to be Markdown without HTML, and comments are invisible in every viewer. The equivalents:

| Marker in an HTML comment | ITA-MD 1.2 (English / Polish) |
|---|---|
| `<!-- @if EXPRESSION -->` (on its own line) | `> 🔀 ⟦IF EXPRESSION⟧` / `> 🔀 ⟦JEŻELI EXPRESSION⟧` + a blank line |
| `<!-- @if EXPRESSION \| stub=number -->` | `· stub: number` / `· zaślepka: numer` |
| `… \| stub=title` / `… \| stub=none` | `· stub: title` / `· stub: none` (`· zaślepka: tytuł` / `· zaślepka: brak`) |
| `<!-- @elif EXPRESSION -->` | `> 🔀 ⟦ELSE IF EXPRESSION⟧` / `> 🔀 ⟦ALBO JEŻELI EXPRESSION⟧` + a blank line |
| `<!-- @else -->` | `> 🔀 ⟦ELSE⟧` / `> 🔀 ⟦W PRZECIWNYM RAZIE⟧` + a blank line |
| `<!-- @end -->` | `> 🔀 ⟦END⟧` / `> 🔀 ⟦KONIEC⟧` + a blank line |
| `<!-- @table … -->` | `> 🔀 ⟦TABLE · columns: level⟧` / `> 🔀 ⟦TABELA · kolumny: poziom⟧` + a blank line |
| `<!-- @if X -->` … `<!-- @end -->` inside a line | `⟦IF X⟧` … `⟦END⟧` / `⟦JEŻELI X⟧` … `⟦KONIEC⟧` |
| `<!-- @row EXPRESSION -->` | `⟦ROW EXPRESSION⟧` / `⟦WIERSZ EXPRESSION⟧` at the start of the first cell |

Procedure:

1. Replace every block marker with a directive line and **insert one blank line after it**. Removing "the directive line with one blank line" then restores exactly the original layout.
2. Replace inline and row markers in place.
3. Verification: the deliverables generated before and after the migration must be byte-identical.
4. Leftover check: every comment `<!-- @if|elif|else|end|row|table … -->` in a source is error IMD-701.

```markdown itamd id=leftover expect=IMD-701
<!-- @if express -->

6. **Express delivery.** Dispatch on the day of the order.
```

---

## 21. Worked example: a service catalogue

A short service catalogue with three plans, extras and a delivery method. The files of the example are in the folder [examples/](examples/): the settings `itamd.json`, the vocabulary `itamd-vocabulary.json`, the source with English keywords `catalogue.md`, the same source with Polish keywords `katalog.md`, and the fact sets `facts-basic.json` and `facts-premium.json`. You can open them in mdread and compile them with md2html or md2docx.

### 21.1 Source

```markdown itamd id=catalogue expect=ok vocabulary=voc-catalogue settings=set-catalogue file=examples/catalogue.md
# Service catalogue (example)

## 1. Plans and prices

> 🔀 ⟦TABLE · columns: level⟧

| Item | Basic | Standard | Premium |
|---|--:|--:|--:|
| **Monthly fee** | €10 | €25 | €60 |
| **Orders included** | 20 | 100 | unlimited |
| **Phone support** | — | business hours | 24/7 |

a. The monthly fee covers the orders included⟦IF plan >= Standard⟧ and phone support⟦END⟧.

b. Each order above the number included costs €0.50. Delivery terms are in [section 2](#delivery).

> 🔀 ⟦IF plan == Premium⟧

c. **Account manager.** A named account manager handles your orders.
> 🔀 ⟦END⟧


> 🔀 ⟦IF express⟧

d. **Express delivery.** Orders placed before noon leave the warehouse the same day.
> 🔀 ⟦END⟧


## {#delivery} 2. Delivery

> 🔀 ⟦IF delivery == Courier · stub: none⟧

A courier delivers your orders to the address in your account.
> 🔀 ⟦ELSE IF delivery == Pickup⟧

Your orders wait at the pickup point for seven days.
> 🔀 ⟦ELSE⟧

You choose the delivery method with each order.
> 🔀 ⟦END⟧


> 🔀 ⟦IF gift_wrap or insurance⟧

## 3. Extras

| No. | Extra | Fee |
|---|---|---|
| ⟦ROW gift_wrap · stub: number⟧**3.1** | Gift wrapping | €2 per order |
| ⟦ROW insurance · stub: number⟧**3.2** | Parcel insurance | 1% of the order value |
> 🔀 ⟦END⟧
```

What the directives say:

- **Section 1**: the price table shows only the column of the plan from the fact set (`TABLE`); the phone support row disappears in the `Basic` plan ("—"). The addition in item a applies to the plans from `Standard`. Item c applies only to the `Premium` plan, item d only to a customer with express delivery; both have the default stub `number`, so the letters do not shift. Item b links to the anchor of section 2.
- **Section 2**: three branches by delivery method; `stub: none` changes nothing, because the `ELSE` branch always exists, while stub `number` would need a designated unit (IMD-602).
- **Section 3**: the whole section for customers with at least one extra; the rows of extras not bought stay with a stub in a cell (`number`), because items 3.1 and 3.2 are numbered.

### 21.2 Settings, vocabulary and fact sets

```json itamd-settings id=set-catalogue file=examples/itamd.json
{
  "standard": "ITA-MD 1.2",
  "stubs": {
    "block": "Not included in your plan.",
    "cell": "not included"
  },
  "levels": {
    "fact": "plan",
    "values": ["Basic", "Standard", "Premium"]
  },
  "constants": ["Courier", "Pickup"]
}
```

```json itamd-vocabulary id=voc-catalogue settings=set-catalogue file=examples/itamd-vocabulary.json
{
  "standard": "ITA-MD 1.2",
  "name": "service catalogue (example)",
  "description": "Facts of the worked example in the ITA-MD handbook.",
  "facts": {
    "plan": {
      "type": "level",
      "label": "plan",
      "description": "Service plan: Basic, Standard or Premium (levels in itamd.json)"
    },
    "express": {
      "type": "boolean",
      "label": "express delivery",
      "description": "Same-day dispatch of orders placed before noon"
    },
    "gift_wrap": {
      "type": "boolean",
      "label": "gift wrapping",
      "description": "Extra 3.1"
    },
    "insurance": {
      "type": "boolean",
      "label": "parcel insurance",
      "description": "Extra 3.2"
    },
    "delivery": {
      "type": "enum",
      "values": ["Courier", "Pickup"],
      "label": "delivery method",
      "description": "Courier or Pickup; empty when the customer chooses with each order"
    }
  }
}
```

A customer on the `Basic` plan with gift wrapping and collection at a pickup point:

```json itamd-facts id=facts-basic file=examples/facts-basic.json
{
  "plan": "Basic",
  "express": false,
  "gift_wrap": true,
  "insurance": false,
  "delivery": "Pickup"
}
```

A customer on the `Premium` plan with express delivery and insurance, who chooses the delivery method with each order:

```json itamd-facts id=facts-premium file=examples/facts-premium.json
{
  "plan": "Premium",
  "express": true,
  "gift_wrap": false,
  "insurance": true,
  "delivery": ""
}
```

### 21.3 The deliverable for the Basic plan

```markdown itamd-output source=catalogue facts=facts-basic vocabulary=voc-catalogue settings=set-catalogue
# Service catalogue (example)

## 1. Plans and prices

| Item | Basic |
| --- | --: |
| **Monthly fee** | €10 |
| **Orders included** | 20 |

a. The monthly fee covers the orders included.

b. Each order above the number included costs €0.50. Delivery terms are in [section 2](#delivery).

c. Not included in your plan.

d. Not included in your plan.

## {#delivery} 2. Delivery

Your orders wait at the pickup point for seven days.

## 3. Extras

| No. | Extra | Fee |
|---|---|---|
| **3.1** | Gift wrapping | €2 per order |
| **3.2** | not included |  |
```

### 21.4 The deliverable for the Premium plan

```markdown itamd-output source=catalogue facts=facts-premium vocabulary=voc-catalogue settings=set-catalogue
# Service catalogue (example)

## 1. Plans and prices

| Item | Premium |
| --- | --: |
| **Monthly fee** | €60 |
| **Orders included** | unlimited |
| **Phone support** | 24/7 |

a. The monthly fee covers the orders included and phone support.

b. Each order above the number included costs €0.50. Delivery terms are in [section 2](#delivery).

c. **Account manager.** A named account manager handles your orders.

d. **Express delivery.** Orders placed before noon leave the warehouse the same day.

## {#delivery} 2. Delivery

You choose the delivery method with each order.

## 3. Extras

| No. | Extra | Fee |
|---|---|---|
| **3.1** | not included |  |
| **3.2** | Parcel insurance | 1% of the order value |
```

### 21.5 The same source with Polish keywords

`katalog.md` differs from `catalogue.md` only in the keywords and options. With the same settings it gives the same deliverable (the stubs come from the settings, so they do not depend on the language):

```markdown itamd id=katalog expect=ok vocabulary=voc-catalogue settings=set-catalogue file=examples/katalog.md
# Service catalogue (example)

## 1. Plans and prices

> 🔀 ⟦TABELA · kolumny: poziom⟧

| Item | Basic | Standard | Premium |
|---|--:|--:|--:|
| **Monthly fee** | €10 | €25 | €60 |
| **Orders included** | 20 | 100 | unlimited |
| **Phone support** | — | business hours | 24/7 |

a. The monthly fee covers the orders included⟦JEŻELI plan >= Standard⟧ and phone support⟦KONIEC⟧.

b. Each order above the number included costs €0.50. Delivery terms are in [section 2](#delivery).

> 🔀 ⟦JEŻELI plan == Premium⟧

c. **Account manager.** A named account manager handles your orders.
> 🔀 ⟦KONIEC⟧


> 🔀 ⟦JEŻELI express⟧

d. **Express delivery.** Orders placed before noon leave the warehouse the same day.
> 🔀 ⟦KONIEC⟧


## {#delivery} 2. Delivery

> 🔀 ⟦JEŻELI delivery == Courier · zaślepka: brak⟧

A courier delivers your orders to the address in your account.
> 🔀 ⟦ALBO JEŻELI delivery == Pickup⟧

Your orders wait at the pickup point for seven days.
> 🔀 ⟦W PRZECIWNYM RAZIE⟧

You choose the delivery method with each order.
> 🔀 ⟦KONIEC⟧


> 🔀 ⟦JEŻELI gift_wrap or insurance⟧

## 3. Extras

| No. | Extra | Fee |
|---|---|---|
| ⟦WIERSZ gift_wrap · zaślepka: numer⟧**3.1** | Gift wrapping | €2 per order |
| ⟦WIERSZ insurance · zaślepka: numer⟧**3.2** | Parcel insurance | 1% of the order value |
> 🔀 ⟦KONIEC⟧
```

```markdown itamd-output source=katalog facts=facts-basic vocabulary=voc-catalogue settings=set-catalogue
# Service catalogue (example)

## 1. Plans and prices

| Item | Basic |
| --- | --: |
| **Monthly fee** | €10 |
| **Orders included** | 20 |

a. The monthly fee covers the orders included.

b. Each order above the number included costs €0.50. Delivery terms are in [section 2](#delivery).

c. Not included in your plan.

d. Not included in your plan.

## {#delivery} 2. Delivery

Your orders wait at the pickup point for seven days.

## 3. Extras

| No. | Extra | Fee |
|---|---|---|
| **3.1** | Gift wrapping | €2 per order |
| **3.2** | not included |  |
```

### 21.6 The same source without compiling

md2docx without `--itamd-profile` (or md2html `--strip-notes`) removes the directives but keeps the text of **all** branches: all plan columns, items c and d, all three delivery descriptions and both extras rows, and warns that the result is a source. Such a document is good for reviewing the content, but it is not a deliverable for a customer. This is how it looks on the smaller example from 4.3:

```markdown itamd-stripped source=pair-en
4. **Express delivery.** We ship the parcel on the day of the order.

We gift-wrap your ordership your order in a plain box.
```

---

## 22. Implementation conformance

| Implementation | Role | State against ITA-MD 1.2 |
|---|---|---|
| md-files 0.7.0 (`md-core`, mdread, md2html, md2docx) | compiler, viewer, converter | conforming; the examples of this handbook (English and Polish) are its tests |

Other implementations (for example document generators in other projects) conform when they give the same result for every example of this handbook: the same diagnostic codes, the same text after removing the directives, and a byte-identical deliverable.

**Typical implementation deviations** that the example set guards against:

1. **Code is not excluded.** Directives in code spans are evaluated and removed. Standard: 4.9.
2. **A line with two spaces after `>`** (`>  🔀 ⟦ELSE⟧`) passes the check and stays in the deliverable. Standard: IMD-004.
3. **The order of inline directives** is not checked (only `IF` and `END` are counted), so `⟦END⟧ … ⟦IF …⟧` passes. Standard: IMD-201, IMD-202.
4. **Superfluous expressions and options are silently ignored**: `⟦END express⟧`, a stub on `ELSE IF` or on an inline directive. Standard: IMD-011, IMD-008.
5. **`ROW` outside the first cell** is treated as a row directive (with a false condition the whole row disappears). Standard: IMD-301.
6. **A chain of comparisons** (`Basic < plan < Premium`) is accepted. Standard: IMD-401.
7. **No space between 🔀 and `⟦`** is accepted as a correct block line. Standard: IMD-004.
8. **Only one keyword language**, or default stubs in the wrong language. Standard: 4.3, 13.2.
9. **Anchors changed or removed by the compiler**, or a stub that keeps the unit's anchor. Standard: 12.3.

---

## 23. Glossary

| Term | Meaning |
|---|---|
| **anchor** | a stable identifier of a unit, `{#id}` at the start of its text |
| **block** | a part of a source from `⟦IF⟧` to `⟦END⟧` on block directive lines |
| **block line** | a line `> 🔀 ⟦…⟧` with a block or table directive |
| **branch** | a part of a block or an inline group after `IF`, `ELSE IF` or `ELSE` |
| **canonical form** | a directive written with single spaces and with the options in the language of the keyword (4.6) |
| **clean-up** | the last pass of compilation (13.6) |
| **compiler** | a tool that evaluates directives and produces a deliverable |
| **constant** | an identifier that starts with an uppercase letter (for example `Premium`, `Courier`); its value is its name |
| **converter without compilation** | a tool that removes directives and keeps all branches (the result is not a deliverable) |
| **deliverable** | the result of compiling a source for one fact set; the document for one configuration |
| **designation** | the number or letter of a unit (`A4.`, `§ 1a.`, `6.`, `a.`) that stays in the stub |
| **directive** | an instruction in the brackets `⟦ ⟧`: block, inline, row or table |
| **editorial unit** | a clause, an item, a letter, a position or a section with a designation |
| **fact** | a named value of a configuration that an expression can use; an identifier that starts with a lowercase letter |
| **fact set** | a JSON object with the values of the facts of one configuration |
| **fact vocabulary** | your project's `itamd-vocabulary.json` or `itamd-slownik.json`: which facts exist, of which type, with which labels |
| **fail closed** | the principle that a compiler produces no result on any error |
| **internal link** | a link `[text](#id)` to an anchor in the same document |
| **level** | a value from the ordered list in the settings (for example `Basic` < `Standard` < `Premium`); the only values with an order |
| **pass** | one stage of compilation (chapter 14) |
| **plain text** | the text without anchors and with links replaced by their text (`plain`, 12.3) |
| **profile** | in the md-files tools: the fact set of one configuration |
| **settings file** | your project's `itamd.json`: stubs, levels, constants |
| **source** | an `.md` file with directives (and notes) from which deliverables are compiled |
| **stub** | what remains of a unit that does not apply: the designation and the stub sentence, or a cell with the stub text |
| **viewer** | a tool that shows a source with all branches |
| **working note** | a quote that starts with an emoji; visible in the source, removed from the output document |

---

## 24. Cheat sheet

| Goal | English form | Polish form |
|---|---|---|
| conditional block | `> 🔀 ⟦IF expression⟧` + blank line … `> 🔀 ⟦END⟧` + blank line | `> 🔀 ⟦JEŻELI expression⟧` … `> 🔀 ⟦KONIEC⟧` |
| conditional block with the title in the stub | `> 🔀 ⟦IF expression · stub: title⟧` | `> 🔀 ⟦JEŻELI expression · zaślepka: tytuł⟧` |
| conditional fragment without a trace | `> 🔀 ⟦IF expression · stub: none⟧` | `> 🔀 ⟦JEŻELI expression · zaślepka: brak⟧` |
| another branch of a block | `> 🔀 ⟦ELSE IF expression⟧` | `> 🔀 ⟦ALBO JEŻELI expression⟧` |
| "in all other cases" branch | `> 🔀 ⟦ELSE⟧` | `> 🔀 ⟦W PRZECIWNYM RAZIE⟧` |
| fragment of a sentence | `⟦IF expression⟧text⟦ELSE⟧other text⟦END⟧` | `⟦JEŻELI expression⟧text⟦W PRZECIWNYM RAZIE⟧other text⟦KONIEC⟧` |
| conditional table row | `\| ⟦ROW expression⟧text \| … \|` | `\| ⟦WIERSZ expression⟧text \| … \|` |
| row with a stub | `\| ⟦ROW expression · stub: number⟧**5.1** \| … \|` | `\| ⟦WIERSZ expression · zaślepka: numer⟧**5.1** \| … \|` |
| table with the configuration's level column | `> 🔀 ⟦TABLE · columns: level⟧` + blank line + table | `> 🔀 ⟦TABELA · kolumny: poziom⟧` |
| anchor and link | `## {#returns} 5. Returns` … `[returns](#returns)` | the same |
| plan from `Standard` | `plan >= Standard` | the same |
| one of several values | `support in [Phone, Dedicated]` | the same |
| both extras | `gift_wrap and insurance` | the same |
| express without gift wrapping | `express and not gift_wrap` | the same |
| levels, stubs, constants | `itamd.json` (chapter 10) | the same |
