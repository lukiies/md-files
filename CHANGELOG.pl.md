# Historia zmian

[English](CHANGELOG.md) · **Polski**

Wszystkie ważne zmiany w md-files są opisane w tym pliku.

Format opiera się na [Keep a Changelog](https://keepachangelog.com/pl/),
a projekt stosuje [wersjonowanie semantyczne](https://semver.org/lang/pl/).

## [0.7.0] - 2026-12-15

Twój język, Twoje dokumenty. Narzędzia mówią po polsku w polskim systemie,
a po angielsku w każdym innym; dyrektywy ITA-MD 1.2 można pisać po polsku
albo po angielsku, a wszystkie wartości właściwe dla rodzaju dokumentów
pochodzą z pliku ustawień; diagramy w Wordzie dopasowują się do jasnego
i ciemnego trybu.

### Dodane
- **Wszystkie narzędzia** — interfejs w języku systemu: po polsku
  w polskim systemie, w innym po angielsku; `MDFILES_LANG=pl|en` wybiera
  język samodzielnie (`md_core::i18n`).
- **ITA-MD 1.2** — angielskie dyrektywy równoważne polskim: `IF`, `ELSE IF`,
  `ELSE`, `END`, `ROW`, `TABLE`, `stub: number|title|none`,
  `columns: level`; oba języki dają ten sam wynik, także wymieszane w jednym
  dokumencie.
- **ITA-MD 1.2** — plik ustawień `itamd.json` (klucze polskie albo
  angielskie): uporządkowane poziomy i fakt, który je przechowuje, brzmienie
  zaślepek i znane stałe. Bez pliku zaślepki domyślne to „Nie dotyczy.” /
  „Not applicable.” w języku dyrektywy. Nowe kody IMD-308 (TABELA bez
  poziomów) i IMD-507 (nieprawidłowy plik ustawień).
- **ITA-MD 1.1** — kotwice `{#id}` na początku bloku i odnośniki wewnętrzne
  `[tekst](#id)`: HTML dostaje atrybuty `id`, odnośnik do nieistniejącej
  kotwicy jest drukowany jako tekst, Word dostaje tekst bez kotwic. Zaślepka
  nie ma kotwicy. Nowy kod IMD-801 (powtórzona kotwica; wzajemnie wyłączne
  gałęzie jednego bloku mogą mieć tę samą kotwicę). `md_core::itamd::plain`
  daje tekst bez kotwic i odnośników ITA-MD (`#id`, `https://…`) do
  porównywania treści.
- **Testy** — regresja ITA-MD 1.0: dokument 1.0 daje w każdej konfiguracji
  dokładnie tę stronę, którą dawał md2html 0.6.0.
- **docs/ITA-MD** — pełny podręcznik po angielsku (`handbook-ITA-MD.md`) obok
  polskiego, z neutralnym przykładem (`docs/ITA-MD/examples/`: katalog usług
  z planami Basic, Standard i Premium). Przykłady obu podręczników są
  testami.

### Zmienione
- **mdread** — diagramy mermaid w eksporcie do Worda mają przezroczyste tło
  i kolory czytelne na białej i na czarnej stronie, więc dopasowują się do
  jasnego albo ciemnego trybu Worda w chwili otwarcia dokumentu.
- **ITA-MD** — w narzędziach nie ma już nic wbudowanego na stałe dla
  jednego rodzaju dokumentów: poziomy, brzmienie zaślepek i stałe pochodzą
  z `itamd.json`; identyfikator zaczynający się wielką literą jest stałą,
  małą literą — faktem. Słownik przyjmuje klucze angielskie i nazwę
  `itamd-vocabulary.json`.
- **Dokumentacja** — README, historia zmian i podręcznik najpierw po
  angielsku, obok wersje polskie.
- **mdread** — w Windows tryby testów dymnych (`MDREAD_SMOKE…`) działają na
  osobnym pulpicie, który nigdy nie jest pokazywany, z własnym folderem
  danych WebView2, więc test nigdy nie zabiera fokusu programowi, w którym
  pracujesz (ukryte okno nie wystarczało: WebView przy starcie przenosił
  fokus).

### Usunięte
- Przykłady, dane testowe i test porównawczy pochodzące z prywatnego
  projektu; zastąpione wygenerowanymi, neutralnymi przykładami, które
  sprawdzają te same funkcje.

## [0.6.0] - 2026-12-15

Udostępniaj to, co czytasz. mdread publikuje oglądany dokument na Twoim
serwerze WWW i podaje Ci adres; eksport do Worda zachowuje diagramy
i wygląda jak dokument napisany w Wordzie.

### Dodano
- **mdread** — „Eksport”: publikowanie dokumentu jako samodzielnej strony
  HTML na serwerze WWW. „Ustaw.” zapisuje miejsce docelowe (`<alias ssh>:/folder/`,
  jak w `scp`) i adres publiczny folderu w pliku ustawień mdread, więc
  obowiązują dla każdego dokumentu; przycisk „Eksport” pojawia się tylko,
  gdy oba są ustawione. Pyta o nazwę pliku, przed zastąpieniem pliku już
  obecnego na serwerze pyta o zgodę i pokazuje pełny adres z przyciskami
  „Kopiuj” i „Otwórz” — adres jest już w schowku.
- **mdread** — wbudowany klient SFTP (`russh`, `russh-sftp`; protokół,
  którego dziś używa `scp`), więc programy `scp` i `ssh` nie są potrzebne:
  alias jest czytany z `~/.ssh/config` (`ssh2-config`), logowanie używa klucza
  aliasu, a klucz serwera musi już być w `~/.ssh/known_hosts` — nieznany lub
  zmieniony klucz jest odrzucany.
- **mdread** — diagramy mermaid w eksporcie do Worda są obrazami rysowanymi
  przez mermaid.js mdread (jasny motyw), a nie tekstem źródłowym.
- **md-core** — `export::mermaid_blocks` / `replace_mermaid_blocks`,
  `export::word_reference_docx` (szablon Worda), `base64_decode`.
- **Instalator dla Windows** — `md-files-<wersja>-setup.exe` (Inno Setup,
  dla bieżącego użytkownika, bez uprawnień administratora, po polsku lub
  angielsku) i przenośny ZIP są dołączane do każdego wydania. Opcje: PATH,
  pozycje w menu Eksploratora, mdread jako domyślny program dla `.md`, skrót
  w menu Start; odinstalowanie w Ustawienia → Aplikacje. CI buduje
  instalator, instaluje go na czystej maszynie, uruchamia zainstalowany
  mdread, odinstalowuje go i sprawdza, że nic nie zostało
  (`install/md-files.iss`, `install/test-installer.ps1`).
- **CI** — tag wydania niezgodny z wersją w `Cargo.toml` przerywa budowę.
- **mdread** — `MDREAD_SMOKE_PUBLISH=<nazwa>`: tryb testu end-to-end dla
  „Eksportu”; `MDREAD_CONFIG` i `MDREAD_SSH_DIR` kierują mdread do własnego
  pliku ustawień i folderu ssh testu (testy nigdy nie dotykają plików
  użytkownika ani prawdziwego serwera).
- **Dokumentacja** — README i historia zmian po angielsku i po polsku
  (`README.pl.md`, `CHANGELOG.pl.md`); instalacja z plików wydania na
  początku README.

### Zmieniono
- **mdread** — zasobnik zwinięty do jednej słabo widocznej ikony (20 %),
  która po najechaniu myszą rozwija się w pełny, nieprzezroczysty rząd
  przycisków.
- **mdread** — eksport do Worda używa stylów pustego dokumentu bieżącego
  Worda: czcionki motywu (Aptos / Aptos Display), Normalny 11 pt,
  Nagłówek 1 20 pt, Nagłówek 2 16 pt, Nagłówek 3 14 pt, Tytuł 28 pt, kod
  czcionką Consolas (wcześniej Montserrat 9 pt i Courier New).
- **mdread** — Escape najpierw zamyka otwarte okienko, a okno programu tylko
  wtedy, gdy żadne okienko nie jest otwarte.
- Wymagany jest Rust 1.89 lub nowszy (wymaga go klient SFTP).

## [0.5.0] - 2026-12-15

Zapisuj to, co czytasz. mdread zapisuje oglądany dokument jako Markdown,
samodzielną stronę HTML albo dokument Word, z zasobnika unoszącego się
w rogu strony albo jednym skrótem dla każdego formatu — bez zabierania
programowi choćby kawałka okna. Dokumenty Word powstają w mdread; program
pandoc nie jest do nich potrzebny.

### Dodano
- **mdread** — zasobnik zapisu w prawym górnym rogu strony: trzy przyciski
  (MD, HTML, DOCX), półprzezroczyste podczas czytania i w pełni widoczne po
  najechaniu myszą; nie zabiera miejsca dokumentowi i przesuwa się pod pasek
  ITA-MD, gdy źródło go ma. Skróty: **Ctrl+S** Markdown, **Ctrl+H** HTML,
  **Ctrl+W** Word. Każdy otwiera „Zapisz jako” w folderze dokumentu
  z podpowiedzianą nazwą; komunikat w rogu podaje wynik albo przyczynę
  błędu. Markdown to kopia źródła bajt w bajt; HTML i Word dostają wersję
  docelową (bez notatek roboczych, ITA-MD skompilowane dla zestawu faktów
  aktywnego „Podglądu dla profilu…”, w przeciwnym razie usunięte
  z zachowaniem wszystkich gałęzi i z ostrzeżeniem). Konwersja działa w tle,
  więc duży dokument nie zawiesza okna, a zapis nigdy nie nadpisuje pliku
  źródłowego.
- **md-core** — moduł `export`, wspólny dla narzędzi: `deliverable` (krok
  źródło → wersja docelowa), `inline_local_images`, `standalone_html` oraz,
  z funkcją `docx`, `docx_bytes`: dokumenty Word tworzone w programie przez
  bibliotekę `md2star-rs` (bez sieci, bez pandoc), z rozdzieleniem dwóch
  następujących po sobie tabel (Word by je scalił). `itamd::
  compile_with_facts_file` to jeden krok kompilacji wszystkich narzędzi.
- **mdread** — `MDREAD_SMOKE_EXPORT=<folder>`: tryb testu end-to-end,
  w którym strona naciska trzy skróty i klika trzy przyciski; kończy się
  kodem 0 tylko wtedy, gdy wszystkie sześć plików powstało i jest poprawnych.

### Zmieniono
- **mdread** — tryby testu dymnego nie pokazują już okna ani nie przejmują
  fokusu.
- **md2html** — wbudowywanie obrazów (`--embed`) i kompilacja ITA-MD
  pochodzą z `md-core` (wynik bez zmian).
- Wymagany jest Rust 1.88 lub nowszy (wymaga go biblioteka eksportu do
  Worda).

## [0.4.0] - 2026-10-12

ITA-MD 1.0: dyrektywy warunkowe w źródłach Markdown. Jedno źródło mówi,
w której konfiguracji obowiązuje blok, wiersz tabeli albo fragment zdania;
narzędzia pokazują takie źródła, usuwają dyrektywy z ostrzeżeniem albo
kompilują źródło dla jednej konfiguracji. Standard opisuje własny podręcznik
i ma numerację wersji niezależną od narzędzi.

### Dodano
- **docs/ITA-MD** — *Podręcznik standardu ITA-MD* (wersja 1.0): model
  źródło → wersja docelowa, poziomy zgodności (autor, czytnik, kompilator),
  reguły leksykalne i pełna gramatyka, każda dyrektywa z poprawnymi
  i błędnymi przykładami, zagnieżdżanie, tabele GFM, wyrażenia, plik
  słownika faktów `itamd-slownik.json` i zestawy faktów, semantyka kompilacji
  z dokładnym brzmieniem zaślepek, kolejność przebiegów, zachowanie przy
  błędzie (fail-closed), katalog błędów IMD-001…IMD-701, zasady pisania,
  czytanie źródeł w mdread, migracja z tymczasowych znaczników w komentarzach
  HTML, pełny przykład i słowniczek. Standard ma własną historię
  zmian (`docs/ITA-MD/CHANGELOG.md`, ITA-MD MAJOR.MINOR). Przykłady
  z podręcznika są wykonywalnymi testami.
- **md-core** — moduł `itamd`: analizator leksykalny świadomy kodu i kontrola
  z pełnym katalogiem błędów (`check`), wyświetlanie w czytniku (`annotate`:
  obramowane gałęzie, czytelne etykiety warunków, plakietki zaślepek,
  etykiety wierszy i tabel, panel problemów, pasek pokaż/ukryj; jasna
  i ciemna paleta, bez zasobów zewnętrznych), `strip_directives`, kompilator
  (`compile`, z `project` i `cleanup` dla generatorów z własnymi krokami),
  wczytywanie słownika i zestawów faktów oraz mały, ścisły czytnik JSON.
  Wynik kompilatora został sprawdzony bajt w bajt z istniejącą implementacją
  wzorcową.
- **mdread** — źródła z dyrektywami są pokazywane z adnotacjami,
  z przełącznikiem „Warunki: pokaż / ukryj” (zapamiętywanym w pliku ustawień)
  i przyciskiem „Podgląd dla profilu…”, który kompiluje źródło dla wybranego
  zestawu faktów (zaślepki przygaszone; `--itamd-profile FAKTY` otwiera
  podgląd od razu). Tryb testu dymnego podaje, ile etykiet ITA-MD
  i przygaszonych zaślepek strona wyświetliła.
- **md2html** — źródła są domyślnie wyświetlane z adnotacjami (tak jak
  w mdread); `--itamd-profile FAKTY` kompiluje.
- **md2docx** — `--itamd-profile FAKTY` kompiluje przed konwersją.

### Zmieniono
- **md2docx** i **md2html --strip-notes** usuwają dyrektywy ITA-MD
  (zachowując wszystkie gałęzie) i ostrzegają „plik zawiera dyrektywy
  ITA-MD 1.0 — to źródło, nie egzemplarz; użyj kompilatora”; `md2docx --final`
  odmawia przetworzenia źródła, w którym zostały dyrektywy.

### Poprawiono
- **md-core** — notatki robocze są rozpoznawane po emoji jako pierwszym
  znaku, a nie po „dowolnym znaku powyżej U+00FF”: cytaty zaczynające się od
  polskiej litery lub cudzysłowu (`> „Cytat…”`, `> Łukasz …`) nie są już
  usuwane z wersji docelowych.
- **md-core** — usuwanie notatek, komentarzy i dyrektyw nigdy nie dotyka
  bloków kodu ani kodu w tekście, więc dokumenty pokazujące notatki lub
  dyrektywy jako przykłady je zachowują; scalanie pustych wierszy nie zmienia
  już bloków kodu.

## [0.3.1] - 2026-08-12

### Poprawiono
- **md2docx** — dane podane przez użytkownika są sprawdzane przed szukaniem
  programu pandoc: brak pliku `--reference-doc` i blokada `--final` dla `TBC`
  zgłaszają własne błędy na komputerach bez pandoc, zamiast ginąć pod
  instrukcją instalacji „pandoc not found”. Plik tymczasowy bez notatek jest
  też sprzątany, gdy okazuje się, że pandoc nie ma.

## [0.3.0] - 2026-08-12

Czytnik pamięta swoje okno.

### Dodano
- **mdread** — zapamiętywanie układu okna: położenie, rozmiar i stan
  maksymalizacji są zapisywane w pliku ustawień (`md-files/mdread.conf`
  w folderze ustawień użytkownika, obok powiększenia) przy zamknięciu okna
  i przy każdej zmianie powiększenia, a potem przywracane przy następnym
  uruchomieniu. Wymiary są śledzone tylko wtedy, gdy okno nie jest
  zmaksymalizowane, więc maksymalizacja nigdy nie nadpisuje zwykłego układu.
  Wartości nieprawdopodobne — położenie „zaparkowanego” zminimalizowanego
  okna w Windows, rozmiary poniżej 200 px, uszkodzone wiersze ustawień — są
  odrzucane i zastępowane domyślnym 1000×800, więc uszkodzony plik ustawień
  nigdy nie otworzy okna popsutego ani poza ekranem.

## [0.2.0] - 2026-08-10

Wydanie „źródło i wersja docelowa”: plik `.md` jest źródłem do edycji,
wynik konwersji jest skompilowaną wersją docelową, a notatki robocze nigdy
nie przekraczają tej granicy.

### Dodano
- **md-core** — `strip_source_notes`: usuwa adnotacje istniejące tylko
  w źródle — notatki w cytatach z emoji (`> 🟢 **[DRAFTED]** …`,
  `> 🟠 **[EXPANSION NOTE]** …`, `> 📝 **[WORKING NOTE]** …`,
  `> 🖼️ **[FIGURE NOTE]** …`, `> 📋 **[SOURCE NOTE]** …`, z wierszami
  kontynuacji), komentarze HTML (także wielowierszowe) i dawne same wiersze
  `[DRAFTED…]`/`[EXPANSION NOTE…]`. Notatki-znaczniki `[TABLE OF CONTENTS]`/
  `[TABLE OF FIGURES]`/`[LIST OF TABLES]` są usuwane, ale zgłaszane
  wywołującemu. `count_tbc` liczy zastępniki `TBC` jako całe słowa (jedyny
  zastępnik dopuszczony przez konwencję).
- **md2docx** — domyślnie usuwa notatki robocze przed konwersją;
  `--keep-notes` konwertuje źródło bez zmian; `--final` odmawia konwersji,
  dopóki zostaje jakiś zastępnik `TBC`; notatka-znacznik
  `> 🧭 **[TABLE OF CONTENTS]**` zamienia się w spis treści pandoc.
- **md2html** — `--strip-notes` pokazuje wersję docelową (to samo usuwanie co
  w md2docx); `--save` zapisuje `.html` obok pliku wejściowego (z myślą
  o menu kontekstowym Eksploratora).
- **mdread** — tryb testu dymnego `MDREAD_SMOKE=1`: kończy się kodem 0, gdy
  pierwsza strona zgłosi przez IPC zdarzenie DOMContentLoaded (dowód, że
  obsługa protokołu podała stronę, a WebView ją wyświetlił), kodem 3 po
  przekroczeniu czasu.
- **install-windows.ps1** — pozycje menu kontekstowego Eksploratora dla
  `.md`/`.markdown`: Open in mdread, Convert to HTML, Convert to Word; mdread
  przejmuje też domyślny typ pliku dla rozszerzenia (dla użytkownika)
  i dostaje ikonę pliku.
- Zestawy testów integracyjnych dla wszystkich trzech programów (testy
  end-to-end wiersza poleceń `md2html`, testy `md2docx` z przypadkami
  wymagającymi pandoc pomijanymi, gdy go brak, test dymny wyświetlania
  `mdread` w Windows) i testy jednostkowe pomocniczych funkcji adresów
  i powiększenia w mdread.
- Folder `demo/` z dokumentami do testów ręcznych.

### Poprawiono
- **mdread** w Windows: wry mapuje własne protokoły na
  `https://mdfiles.localhost` tylko wtedy, gdy schemat https jest jawnie
  włączony; bez tego każda strona kończyła się błędem
  `ERR_CONNECTION_REFUSED`. Test dymny pilnuje teraz tej ścieżki.

### Zmieniono
- **md2docx** traktuje `.md` jako źródło do edycji: notatki robocze są teraz
  domyślnie usuwane z `.docx` (dawne zachowanie bez zmian jest dostępne przez
  `--keep-notes`).

## [0.1.0] - 2026-08-05

Pierwsze wydanie: mechanizm wyświetlania z rozwidlenia MDView uogólniony do
zestawu narzędzi działających na wielu systemach.

### Dodano
- **md-core** — wspólny silnik Markdown → HTML przeniesiony z rozwidlenia
  MDView: GFM (tabele, przypisy, przekreślenia, listy zadań), bloki
  diagramów mermaid, kolorowanie kodu highlight.js, odczyt lokalnych obrazów
  z poszerzaniem folderu źródłowego (obrazy spoza folderu dokumentu są
  czytane z dysku, obrazy z innego dysku wbudowywane jako adresy `data:`)
  i nowy punkt zaczepienia do przepisywania odnośników `.md` dla czytników.
  Znacznik UTF-8 BOM na początku dokumentu nie psuje już pierwszego nagłówka.
- **mdread** — czytnik z oknem działający na wielu systemach (wry + tao:
  WebView2 w Windows, WebKitGTK w Linuksie, WKWebView w macOS). Strony są
  podawane na żądanie przez własny protokół `mdfiles`, więc nie ma limitu
  wielkości dokumentu, a odnośniki między plikami .md działają z historią
  Wstecz/Dalej. Odświeżanie na żywo (sprawdzanie dat zmian, plik nigdy nie
  jest trzymany otwarty, pozycja przewinięcia zachowana), powiększenie
  zapamiętywane w pliku ustawień, wykrywanie trybu ciemnego systemu
  z wymuszeniem `--dark`/`--light`, wbudowane biblioteki mermaid/highlight
  działające bez internetu, ESC zamyka, Ctrl+O otwiera plik.
- **md2html** — samodzielny konwerter (następca trybów `--html`/`--body`
  z MDView): domyślnie strony z bibliotekami z CDN, `--embed` dla w pełni
  samodzielnego pliku działającego bez internetu z wbudowanymi bibliotekami
  i obrazami lokalnymi, `--dark`, `--title`, wejście ze standardowego
  wejścia.
- **md2docx** — nakładka na pandoc do tworzenia plików Word
  z `--reference-doc`, `--toc`, automatyczną ścieżką zasobów i wyszukiwaniem
  programu pandoc (PATH, miejsce instalacji dla użytkownika w Windows,
  typowe ścieżki w systemach Unix).
- Skrypty instalacyjne dla Windows (`install\install-windows.ps1`: folder
  programów użytkownika, PATH, rejestracja „Otwórz za pomocą”) i Linuksa/macOS
  (`install/install-unix.sh`: `~/.local/bin` lub `/usr/local/bin`, wpis na
  pulpicie w Linuksie).
- Proces GitHub Actions budujący i testujący na Windows, Linuksie i macOS.
