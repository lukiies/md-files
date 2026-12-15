# Dziennik zmian standardu ITA-MD

Zmiany **standardu** ITA-MD (składni i znaczenia dyrektyw). Numeracja: ITA-MD
MAJOR.MINOR, opisana w rozdziale 2 [podręcznika](podrecznik-ITA-MD.md). Ten
dziennik jest odrębny od dziennika zmian narzędzi md-files
([../../CHANGELOG.pl.md](../../CHANGELOG.pl.md)): wersja narzędzi i wersja
standardu zmieniają się niezależnie. Wersja angielska (główna):
[CHANGELOG.md](CHANGELOG.md).

Zasady wpisów: MAJOR zawiera instrukcję migracji źródeł; MINOR wymienia nowe
słowa kluczowe, opcje i możliwości; poprawki redakcyjne podręcznika bez zmiany
znaczenia wpisuje się z datą pod bieżącą wersją.

## [1.2] - 2026-12-15

### Dodano
- Angielskie słowa kluczowe równoważne polskim: `IF` (`JEŻELI`), `ELSE IF`
  (`ALBO JEŻELI`), `ELSE` (`W PRZECIWNYM RAZIE`), `END` (`KONIEC`), `ROW`
  (`WIERSZ`), `TABLE` (`TABELA`); opcje `stub: number|title|none`
  (`zaślepka: numer|tytuł|brak`) i `columns: level` (`kolumny: poziom`). Oba
  języki dają ten sam wynik, także w jednym dokumencie; postać kanoniczna
  (IMD-005) zapisuje opcje w języku słowa kluczowego.
- Plik ustawień `itamd.json` (szukany jak słownik, od katalogu dokumentu w
  górę; klucze po angielsku albo po polsku): brzmienie zaślepek (`stubs` /
  `zaślepki`), uporządkowane poziomy i fakt poziomu (`levels` / `poziomy`),
  znane stałe (`constants` / `stałe`).
- Zaślepki domyślne bez ustawień, w języku dyrektywy, która zaślepia:
  `Not applicable.` / `not applicable` (angielskie), `Nie dotyczy.` /
  `nie dotyczy` (polskie).
- Słownik faktów z kluczami angielskimi (`name`, `description`, `facts`,
  `type`: `boolean`, `level`, `enum`, `values`, `label`) i nazwa pliku
  `itamd-vocabulary.json`, równoważne polskim.
- Nowe kody: IMD-308 (TABELA bez zdefiniowanych poziomów), IMD-507
  (nieprawidłowy plik ustawień).

### Zmieniono
- Stałą jest każdy identyfikator zaczynający się wielką literą; fakt zaczyna
  się małą literą albo `_`. Stała lista wbudowanych stałych zniknęła.
- Poziomy, ich kolejność i fakt poziomu pochodzą z pliku ustawień zamiast być
  wbudowane. Bez poziomów porównanie kolejności to IMD-403, a `TABELA` to
  IMD-308.
- Ostrzeżenie IMD-404 tylko wtedy, gdy znane są dozwolone stałe (ustawienia,
  poziomy, wartości faktów wyliczeniowych słownika).
- Migracja z 1.0 i 1.1: rozdział 20.1 podręcznika.

## [1.1] - 2026-11-29

### Dodano
- Kotwice jednostek `{#id}` na początku tekstu bloku, odnośniki wewnętrzne
  `[tekst](#id)` i zewnętrzne `[tekst](https://…)`. Kompilator zostawia je bez
  zmian, z wyjątkiem zaślepki, która nie ma kotwicy; przeglądarki zamieniają
  kotwice na identyfikatory elementów, a odnośnik do brakującej kotwicy
  drukują jako sam tekst.
- Tekst bez znaczników (`plain`): tekst bez kotwic, z odnośnikami ITA-MD
  (`#id`, `https://…`) zamienionymi na ich tekst, do porównywania treści.
- Nowy kod IMD-801 (powtórzona kotwica; wzajemnie wyłączne gałęzie jednego
  bloku mogą mieć tę samą kotwicę).

## [1.0] - 2026-10-12

Pierwsza wersja standardu.

### Dodano
- Dyrektywy w nawiasach `⟦ ⟧` (U+27E6, U+27E7) ze słowami kluczowymi
  `JEŻELI`, `ALBO JEŻELI`, `W PRZECIWNYM RAZIE`, `KONIEC`, `WIERSZ`, `TABELA`.
- Cztery rodzaje dyrektyw: blokowa (linia notatki roboczej `> 🔀 ⟦…⟧`, po której
  stoi pusta linia), w linii, wiersza (na początku pierwszej komórki wiersza
  tabeli GFM) i tabeli (`⟦TABELA · kolumny: poziom⟧`).
- Opcje `zaślepka: numer|tytuł|brak` i `kolumny: poziom`, oddzielane kropką
  środkową `·`.
- Wyrażenia: `or`, `and`, `not`, porównania `==`, `!=`, `<`, `<=`, `>`, `>=`
  (kolejność tylko między poziomami), `in` i `not in` z listą stałych; stała
  lista wbudowanych stałych.
- Znaczenie kompilacji: pierwsza prawdziwa gałąź, gałąź `W PRZECIWNYM RAZIE`
  albo zaślepka o stałym, wbudowanym brzmieniu; kolejność przebiegów bloki →
  wiersze → tabele poziomów → w linii → porządkowanie; zasada fail closed.
- Słownik faktów projektu w pliku `itamd-slownik.json` (typy `logiczny`,
  `poziom`, `wyliczeniowy`; etykiety i opisy dla przeglądarek) i zestaw faktów
  w JSON.
- Katalog błędów IMD-001…IMD-701.
- Poziomy zgodności: autor, przeglądarka (z konwerterem bez kompilacji),
  kompilator.

### Zastąpiono
- Prowizoryczne znaczniki w komentarzach HTML (`<!-- @if … -->`, używane
  krótko 2026-10-12, bez numeru wersji). Migracja: rozdział 20.3 podręcznika;
  pozostałości wykrywa błąd IMD-701.
