# md-files

[English](README.md) · **Polski** · Zmiany: [English](CHANGELOG.md) · [Polski](CHANGELOG.pl.md)

Jeden projekt do wszystkiego, co dotyczy Markdown: szybki czytnik działający
na wielu systemach, konwerter do HTML i konwerter do Worda (docx). Napisany
w Rust.

Czytnik jest następcą rozwidlenia (forka) MDView: przejmuje jego możliwości
(bogate wyświetlanie, nawigację po odnośnikach, odświeżanie na żywo, duże
dokumenty, wiele formatów obrazów), ale działa w Windows, Linuksie i macOS,
a nie tylko z WebView2 i Total Commanderem.

## Instalacja

### Windows: instalator (zalecane)

1. Otwórz [najnowsze wydanie](https://github.com/lukiies/md-files/releases/latest).
2. W sekcji **Assets** pobierz `md-files-<wersja>-setup.exe`.
3. Uruchom go. Instaluje tylko dla Twojego konta (bez uprawnień
   administratora) do `%LOCALAPPDATA%\Programs\md-files`, po polsku lub po
   angielsku według języka Windows, i proponuje cztery opcje, wszystkie
   zaznaczone:
   - dodanie `mdread`, `md2html` i `md2docx` do zmiennej PATH,
   - pozycje w menu kontekstowym Eksploratora dla plików `.md` (Open in
     mdread, Convert to HTML, Convert to Word),
   - otwieranie plików `.md` domyślnie w mdread,
   - skrót w menu Start.
4. Gotowe: kliknij dwukrotnie dowolny plik `.md`. Aby usunąć md-files, użyj
   **Ustawienia → Aplikacje** (odinstalowanie usuwa pliki, pozycje
   w Eksploratorze i wpis w PATH).

Instalator nie ma jeszcze podpisu cyfrowego, więc za pierwszym razem
Windows SmartScreen pokaże „System Windows ochronił ten komputer”: wybierz
**Więcej informacji → Uruchom mimo to**. mdread korzysta ze środowiska
Microsoft Edge WebView2, które Windows 10 i 11 już mają.

W tym samym wydaniu jest `md-files-<wersja>-windows-x64.zip`: trzy programy
do używania bez instalacji (rozpakuj w dowolnym miejscu i uruchom
`mdread.exe`).

`md2docx` (i „Convert to Word” w Eksploratorze) wymaga programu pandoc:
`winget install --id JohnMacFarlane.Pandoc`. Zapis do Worda z mdread go nie
wymaga.

### Windows ze źródeł (dla programistów, wymaga Rust)

```powershell
powershell -ExecutionPolicy Bypass -File install\install-windows.ps1
```

Buduje programy, instaluje je do `%LOCALAPPDATA%\Programs\md-files`, dodaje
folder do PATH użytkownika, rejestruje mdread dla `.md`/`.markdown` i dodaje
pozycje w menu Eksploratora. Odinstalowanie: `-Uninstall`.

### Linux

```bash
sudo apt install libwebkit2gtk-4.1-dev libgtk-3-dev   # Debian/Ubuntu
sh install/install-unix.sh
```

Buduje ze źródeł, instaluje do `~/.local/bin` i dodaje wpis „Otwórz za
pomocą” na pulpicie. `md2docx` wymaga programu pandoc (`sudo apt install
pandoc`).

### macOS

```bash
sh install/install-unix.sh    # buduje i instaluje do /usr/local/bin (może zapytać o sudo)
```

`md2docx` wymaga programu pandoc (`brew install pandoc`).

## Narzędzia

| Narzędzie | Co robi |
|-----------|---------|
| `mdread` | Czytnik Markdown z oknem. Przechodzenie między plikami .md przez kliknięcie odnośnika, z historią Wstecz/Dalej. Odświeżanie na żywo, zapamiętany układ okna i powiększenie, tryb ciemny, diagramy mermaid, kolorowanie kodu, obrazy lokalne dowolnej wielkości i liczby. Pokazuje dyrektywy warunkowe ITA-MD jako obramowane, opisane warunki i podgląd źródła skompilowanego dla jednej konfiguracji. Zapisuje oglądany dokument jako Markdown, samodzielny HTML albo Word i publikuje go na Twoim serwerze WWW („Eksport”), z zasobnika w rogu strony. |
| `md2html` | Markdown do HTML. Zwykła strona (biblioteki z CDN) albo w pełni samodzielny plik działający bez internetu (`--embed`: biblioteki i obrazy wbudowane). `--strip-notes` pokazuje wersję docelową (bez notatek roboczych); `--itamd-profile` kompiluje dyrektywy ITA-MD. |
| `md2docx` | Markdown do Worda. Nakładka na pandoc z rozsądnymi ustawieniami (`--reference-doc`, `--toc`, ścieżki zasobów). Traktuje plik .md jako źródło do edycji: notatki robocze są usuwane z pliku .docx (`--keep-notes` wyłącza, `--final` wymusza czystą wersję); `--itamd-profile` kompiluje dyrektywy ITA-MD. |

Wszystkie trzy narzędzia mówią językiem systemu: po polsku w polskim
systemie, po angielsku w każdym innym. Zmienna `MDFILES_LANG=pl` (albo `en`)
pozwala wybrać język samodzielnie.

## Korzystanie z mdread

### Zapis oglądanego dokumentu

W prawym górnym rogu strony unosi się jedna słabo widoczna ikona; po
najechaniu myszą rozwija się w pełny, nieprzezroczysty rząd przycisków. Nie
zabiera miejsca dokumentowi (przy źródłach z paskiem ITA-MD stoi pod nim).
Każdy przycisk zapisu albo jego skrót otwiera okno „Zapisz jako” w folderze
dokumentu:

| Przycisk | Klawisz | Zapisuje |
|----------|---------|----------|
| MD | Ctrl+S | kopię źródła Markdown, bajt w bajt |
| HTML | Ctrl+H | samodzielną jasną stronę (biblioteki i obrazy wbudowane, działa bez internetu) |
| DOCX | Ctrl+W | dokument Word, tworzony w mdread przez bibliotekę `md2star-rs`, bez programu pandoc |

HTML i Word dostają wersję docelową, tak jak w konwerterach: bez notatek
roboczych; dyrektywy ITA-MD skompilowane dla zestawu faktów aktywnego
„Podglądu dla profilu…”, a w przeciwnym razie usunięte z zachowaniem
wszystkich gałęzi i z ostrzeżeniem. W Wordzie diagramy mermaid są obrazami
rysowanymi przez mermaid.js mdread na przezroczystym tle, w kolorach
czytelnych na białej i na czarnej stronie, więc dopasowują się do jasnego
albo ciemnego trybu Worda w chwili otwarcia dokumentu, a style są takie jak w pustym dokumencie bieżącego Worda: treść
i nagłówki czcionkami motywu (Aptos / Aptos Display), Normalny 11 pt,
Nagłówek 1 20 pt, Nagłówek 2 16 pt, Nagłówek 3 14 pt, Tytuł 28 pt, kod
czcionką Consolas. Komunikat w prawym dolnym rogu informuje o każdym zapisie
(albo o przyczynie błędu). Zapis nigdy nie nadpisuje pliku źródłowego.

### Publikowanie na serwerze WWW („Eksport”)

„Ustaw.” (ustawienia) prosi o dwie rzeczy, zapamiętywane w pliku ustawień
mdread dla każdego otwieranego dokumentu:

* **miejsce docelowe**, zapisane tak jak w `scp`: alias ssh i folder, np.
  `www:/var/www/pliki/`;
* **adres publiczny** tego folderu, np. `pliki.example.com` (`https://`
  zostanie dopisane).

Gdy oba są ustawione, pojawia się przycisk „Eksport”. Pyta o nazwę pliku
(podpowiada `<dokument>.html`), tworzy tę samą samodzielną stronę co Ctrl+H
i wysyła ją protokołem SFTP (tym, którego dziś używa `scp`) przez klienta
wbudowanego w mdread, bez uruchamiania programów `scp` ani `ssh`. Plik
o tej samej nazwie na serwerze zostaje zastąpiony dopiero po Twoim
potwierdzeniu. Potem pojawia się pełny adres z przyciskami „Kopiuj”
i „Otwórz”, a adres jest już w schowku.

Połączenie korzysta z Twojego `~/.ssh` dokładnie tak jak `ssh`: `HostName`,
`Port`, `User` i `IdentityFile` aliasu z `~/.ssh/config` (domyślne klucze
`id_ed25519`, `id_ecdsa`, `id_rsa`), a klucz serwera musi już być
w `~/.ssh/known_hosts`. Nieznany lub zmieniony klucz serwera jest
odrzucany, nigdy nie jest przyjmowany po cichu. Klucze chronione hasłem
i agenci ssh nie są jeszcze obsługiwani.

### Klawisze

| Klawisz | Działanie |
|---------|-----------|
| ESC | Zamyka otwarte okienko, a gdy go nie ma, okno programu |
| Ctrl+O | Otwórz plik |
| Ctrl+S / Ctrl+H / Ctrl+W | Zapisz jako Markdown / HTML / Word |
| Ctrl+kółko, Ctrl+`+`/`-` | Powiększenie (zapamiętywane) |
| Ctrl+0 | Powiększenie domyślne |
| Przyciski myszy Wstecz/Dalej | Historia po połączonych plikach .md |

Położenie, rozmiar i maksymalizacja okna są zapamiętywane przy zamknięciu
i przywracane przy następnym uruchomieniu, razem z powiększeniem.

## Wiersz poleceń

```bash
# Czytnik
mdread README.md
mdread --dark notatki.md

# HTML
md2html README.md -o README.html             # strona z bibliotekami z CDN
md2html --embed --dark notatki.md -o n.html  # jeden samodzielny plik bez internetu
cat notatki.md | md2html --body              # sama treść na standardowe wyjście

# Word
md2docx raport.md
md2docx raport.md -o "Raport końcowy.docx" --reference-doc style.docx --toc

# ITA-MD: źródło z dyrektywami warunkowymi, skompilowane dla jednej konfiguracji
mdread --itamd-profile facts-premium.json katalog.md
md2docx katalog.md --itamd-profile facts-premium.json -o "Katalog Premium.docx" --final
```

## Źródło i wersja docelowa: notatki robocze

Narzędzia traktują plik Markdown jak kod źródłowy, a skonwertowany dokument
jak skompilowaną wersję docelową. Notatki robocze żyją w źródle, są dobrze
widoczne w każdym czytniku i nigdy nie trafiają do wyniku konwersji:

```markdown
> 🟢 **[DRAFTED]** ten rozdział jest gotowy
> 🟠 **[EXPANSION NOTE]** później dopisać liczby za III kwartał
> 📝 **[WORKING NOTE]** każda inna dyskusja robocza
> 🖼️ **[FIGURE NOTE]** pochodzenie rysunku / jak go odtworzyć
> 📋 **[SOURCE NOTE]** najważniejsze informacje o budowie i stanie
```

Każdy cytat (blockquote), którego pierwszy wiersz zaczyna się od emoji, jest
notatką. Cały cytat (z wierszami kontynuacji) usuwają: `md2docx` (domyślnie),
`md2html --strip-notes` oraz zapis HTML i Word w mdread. mdread pokazuje
notatki, jak przystało na czytnik. Usuwane są też komentarze HTML
`<!-- … -->`. Po notatce zostaw pusty wiersz, żeby dalszy tekst nie stał się
częścią cytatu. Cytat zaczynający się od litery lub cudzysłowu
(`> „Cytat…”`, `> Łukasz …`) jest zwykłym cytatem i zostaje; notatki
i komentarze pokazane w blokach kodu lub w kodzie w tekście nigdy nie są
ruszane.

Dodatki tej konwencji:

* `> 🧭 **[TABLE OF CONTENTS]**` to notatka-znacznik: jest usuwana, a `md2docx`
  wstawia w jej miejsce spis treści.
* `TBC` to jedyny dopuszczalny zastępnik. Przechodzi do wersji roboczych;
  `md2docx --final` odmawia konwersji, dopóki poza notatkami zostaje jakieś
  `TBC`.

## ITA-MD: dyrektywy warunkowe

Jedno źródło, osobna wersja docelowa dla każdej konfiguracji. ITA-MD 1.2
oznacza, w której konfiguracji obowiązuje blok, wiersz tabeli albo fragment
zdania; kompilator ocenia dyrektywy według faktów jednej konfiguracji
(zestaw faktów w JSON) i tworzy wersję docelową:

```markdown
> 🔀 ⟦JEŻELI plan >= Standard · zaślepka: numer⟧

6. **Wsparcie priorytetowe.** Odpowiedź na zgłoszenie w ciągu jednego dnia roboczego.
> 🔀 ⟦KONIEC⟧

Dostawa ⟦JEŻELI express⟧w ciągu 24 godzin⟦W PRZECIWNYM RAZIE⟧w ciągu pięciu dni roboczych⟦KONIEC⟧.
```

Dyrektywy można pisać po polsku (`JEŻELI`, `ALBO JEŻELI`,
`W PRZECIWNYM RAZIE`, `KONIEC`, `WIERSZ`, `TABELA`) albo po angielsku (`IF`,
`ELSE IF`, `ELSE`, `END`, `ROW`, `TABLE`); oba zapisy dają ten sam wynik,
także wymieszane w jednym dokumencie. Nic nie jest wbudowane na stałe dla
konkretnego rodzaju dokumentów: opcjonalny plik ustawień `itamd.json` obok
źródła określa uporządkowane poziomy (wyżej `plan`: `Basic` < `Standard` <
`Premium`), tekst zastępujący usunięty numerowany punkt (zaślepkę) i znane
stałe; słownik faktów (`itamd-slownik.json`) opisuje fakty. Bloki mogą mieć
kotwice (`{#id}`) i odnośniki do siebie nawzajem (`[zob.](#id)`).

Wiersz dyrektywy blokowej jest notatką roboczą z emoji 🔀, więc każde
narzędzie znające konwencję notatek nie przenosi go do dokumentów.
W narzędziach md-files:

* `mdread` i `md2html` pokazują źródło z adnotacjami: warunki jako obramowane
  obszary i etykiety, wszystkie gałęzie widoczne, przełącznik „Warunki: pokaż
  / ukryj” i lista problemów z kodami `IMD-nnn`. „Podgląd dla profilu…”
  w mdread (albo `mdread --itamd-profile fakty.json`) pokazuje tekst
  skompilowany dla jednego zestawu faktów.
* `md2html --itamd-profile fakty.json` i `md2docx --itamd-profile
  fakty.json` kompilują; każdy błąd ITA-MD przerywa konwersję.
* Bez profilu `md2docx` i `md2html --strip-notes` usuwają dyrektywy
  z zachowaniem wszystkich gałęzi i ostrzegają, że plik jest źródłem, a nie
  wersją docelową; `md2docx --final` odmawia przetworzenia takiego źródła.

Podręcznik jest jedynym źródłem wiedzy o standardzie: gramatyka, semantyka,
katalog błędów, zasady pisania, pliki ustawień i słownika, migracja i pełny
przykład —
[docs/ITA-MD/podrecznik-ITA-MD.md](docs/ITA-MD/podrecznik-ITA-MD.md) (polski)
i [docs/ITA-MD/handbook-ITA-MD.md](docs/ITA-MD/handbook-ITA-MD.md)
(angielski). Pliki przykładu są w
[docs/ITA-MD/examples/](docs/ITA-MD/examples/). Standard ma własną numerację
wersji (ITA-MD MAJOR.MINOR,
[docs/ITA-MD/CHANGELOG.pl.md](docs/ITA-MD/CHANGELOG.pl.md)).

## Jak to działa

### Wspólny silnik

Wszystkie trzy narzędzia korzystają z jednego silnika (`md-core`): GitHub
Flavored Markdown, przypisy, listy zadań, bloki diagramów ` ```mermaid `,
kolorowanie kodu highlight.js i odczyt obrazów z dysku z poszerzaniem
folderu źródłowego przejętym z MDView (obrazy spoza folderu dokumentu też
się wyświetlają, bez względu na wielkość).

### Budowa mdread (dlaczego jest szybki i nie ma limitu wielkości)

Każda strona jest podawana na żądanie przez własny protokół `mdfiles://`.
Adres strony zawiera pełną ścieżkę pliku Markdown, który wyświetla, więc:

- nic nie jest przekazywane do WebView jako napis — limit 2 MB
  `NavigateToString`, który utrudniał duże dokumenty w MDView, tu nie
  istnieje,
- odnośnik do innego pliku .md to zwykła nawigacja: historia samego WebView
  obsługuje przyciski myszy Wstecz/Dalej między plikami i folderami,
- odświeżanie na żywo to `location.reload()` — plik jest czytany ponownie
  z dysku (sprawdzana jest tylko data zmiany, plik nigdy nie jest trzymany
  otwarty),
- obrazy są przesyłane z dysku z właściwym typem MIME
  (png/jpg/gif/svg/webp/bmp/ico/avif/apng/tiff).

Silniki WebView: WebView2 (Windows), WebKitGTK (Linux), WKWebView (macOS).
Biblioteki mermaid i highlight.js są wbudowane w program — internet nie jest
potrzebny.

## Budowanie ze źródeł

```bash
cargo build --release          # wszystkie trzy narzędzia
cargo test --workspace         # testy silnika, testy wiersza poleceń, przykłady z podręcznika
```

Przykłady z podręczników ITA-MD są testami: każdy oznaczony przykład
w `docs/ITA-MD/podrecznik-ITA-MD.md` i `docs/ITA-MD/handbook-ITA-MD.md` jest
sprawdzany względem `md-core`.

Wymaga Rust 1.89 lub nowszego (wbudowany klient SFTP, `russh`, wymaga 1.89).
CI buduje i testuje na trzech systemach; przy każdym tagu `v*` buduje też
instalator dla Windows, instaluje go na czystej maszynie, uruchamia
zainstalowany mdread, odinstalowuje go i dołącza instalator oraz ZIP do
wydania (`.github/workflows/build.yml`, `install/md-files.iss`,
`install/test-installer.ps1`).

## Układ projektu

```
crates/md-core/    wspólny silnik Markdown -> HTML (biblioteka), notatki robocze,
                   kontrola / adnotacje / kompilator ITA-MD (md_core::itamd),
                   eksport: wersja docelowa, samodzielny HTML, Word (funkcja docx)
crates/mdread/     czytnik z oknem (wry + tao), wbudowane publikowanie SFTP
crates/md2html/    konwerter do HTML (wiersz poleceń)
crates/md2docx/    konwerter do docx (wiersz poleceń, nakładka na pandoc)
docs/ITA-MD/       podręczniki ITA-MD (polski, angielski), historia zmian
                   standardu, pliki przykładu
assets/web/        wbudowane biblioteki mermaid.js / highlight.js
install/           instalator Windows (Inno Setup) i skrypty instalacyjne
```

## Plany

- Kotwice nagłówków (`plik.md#sekcja` przewija do nagłówka)
- Tryb wyjścia w terminalu (ANSI), jak w MDView
- Wyszukiwanie na stronie (Ctrl+F)
- Panel z drzewem plików do przeglądania folderów

## Licencja

MPL-2.0 (przejęta z MDView, którego mechanizm wyświetlania ten projekt
przenosi). Wbudowane: [mermaid](https://github.com/mermaid-js/mermaid) (MIT),
[highlight.js](https://github.com/highlightjs/highlight.js) (BSD-3-Clause).

mdread korzysta też z tych bibliotek (wkompilowanych w program):
[md2star-rs](https://github.com/warith-harchaoui/md2star-rs) (Apache-2.0, eksport do Worda),
[russh](https://github.com/warp-tech/russh) i
[russh-sftp](https://github.com/AspectUnk/russh-sftp) (Apache-2.0, wbudowany klient SFTP),
[ssh2-config](https://github.com/veeso/ssh2-config) (MIT, odczyt `~/.ssh/config`),
[arboard](https://github.com/1Password/arboard) (MIT OR Apache-2.0, schowek),
oraz [wry](https://github.com/tauri-apps/wry) (Apache-2.0 OR MIT),
[tao](https://github.com/tauri-apps/tao) (Apache-2.0) i
[rfd](https://github.com/PolyMeilex/rfd) (MIT). Teksty ich licencji są w repozytoriach tych
projektów.
