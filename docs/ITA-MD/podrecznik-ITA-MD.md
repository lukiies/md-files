# Podręcznik standardu ITA-MD

| Pole | Wartość |
|---|---|
| **Wersja standardu** | ITA-MD 1.2 |
| **Wersja podręcznika** | 1.2 z 2026-12-15 |
| **Status** | Obowiązujący |
| **Właściciel standardu** | projekt md-files |
| **Implementacje** | md-files 0.7.0 (biblioteka `md-core`: kompilator, przeglądarka mdread, konwertery md2html i md2docx) |
| **Wersja główna** | angielska: [handbook-ITA-MD.md](handbook-ITA-MD.md); ten podręcznik jest jej polską wersją z tą samą numeracją rozdziałów |
| **Dziennik zmian standardu** | [CHANGELOG.pl.md](CHANGELOG.pl.md) (po angielsku: [CHANGELOG.md](CHANGELOG.md)); odrębny od wersji narzędzi |
| **Przykłady** | katalog [examples/](examples/) |

Podręcznik jest jedynym źródłem wiedzy o standardzie. Opisuje składnię i znaczenie dyrektyw, plik ustawień, słownik faktów, kotwice i odnośniki, zachowanie kompilatorów, przeglądarek i konwerterów, katalog błędów, reguły autorskie oraz migrację. Gdy implementacja zachowuje się inaczej niż podręcznik, rację ma podręcznik, a rozbieżność trafia do rozdziału 22. Gdy polska wersja różni się od angielskiej, rozstrzyga angielska.

## Spis treści

1. [Cel i model źródło → egzemplarz](#1-cel-i-model-źródło--egzemplarz)
2. [Numeracja i wersjonowanie standardu](#2-numeracja-i-wersjonowanie-standardu)
3. [Poziomy zgodności](#3-poziomy-zgodności)
4. [Leksyka](#4-leksyka)
5. [Gramatyka](#5-gramatyka)
6. [Dyrektywy](#6-dyrektywy)
7. [Zagnieżdżanie](#7-zagnieżdżanie)
8. [Tabele GFM](#8-tabele-gfm)
9. [Wyrażenia](#9-wyrażenia)
10. [Plik ustawień `itamd.json`](#10-plik-ustawień-itamdjson)
11. [Słownik faktów i zestaw faktów](#11-słownik-faktów-i-zestaw-faktów)
12. [Kotwice i odnośniki](#12-kotwice-i-odnośniki)
13. [Semantyka kompilacji](#13-semantyka-kompilacji)
14. [Kolejność przebiegów i jej konsekwencje](#14-kolejność-przebiegów-i-jej-konsekwencje)
15. [Zachowanie kompilatora: fail closed](#15-zachowanie-kompilatora-fail-closed)
16. [Katalog błędów](#16-katalog-błędów)
17. [Reguły autorskie](#17-reguły-autorskie)
18. [Czytanie źródeł w mdread](#18-czytanie-źródeł-w-mdread)
19. [md2html i md2docx](#19-md2html-i-md2docx)
20. [Migracja](#20-migracja)
21. [Przykład: katalog usług](#21-przykład-katalog-usług)
22. [Zgodność implementacji](#22-zgodność-implementacji)
23. [Słowniczek](#23-słowniczek)
24. [Ściąga](#24-ściąga)

### Jak czytać

- Rozdziały 1–3: dla wszystkich. Czym jest ITA-MD, jak się go wersjonuje i czego wymaga od narzędzi.
- Rozdziały 4–12 i 17: dla autorów źródeł. Jak pisać dyrektywy, wyrażenia, ustawienia, słownik faktów, kotwice i odnośniki.
- Rozdziały 13–16: dla twórców kompilatorów. Dokładne znaczenie, kolejność przebiegów, błędy.
- Rozdziały 18–21: narzędzia md-files, migracja i pełny przykład.

Słowa **MUSI**, **NIE MOŻE**, **POWINIEN** i **MOŻE** mają znaczenie normatywne: wymaganie bezwzględne, zakaz, zalecenie, możliwość.

**Przykłady są testami.** Każdy blok kodu z przykładem ITA-MD ma w nagłówku (po nazwie języka) atrybuty, które czyta zestaw testów biblioteki `md-core`: `oczekuj=ok` (przykład poprawny, bez ostrzeżeń), `oczekuj=IMD-101` (dokładnie te kody diagnostyk), `itamd-bez-dyrektyw` (wynik usunięcia dyrektyw), `itamd-egzemplarz` (wynik kompilacji), `itamd-kompilacja` (oczekiwane błędy kompilacji), `itamd-slownik`, `itamd-fakty`, `itamd-ustawienia` (słownik, zestaw faktów, ustawienia) i `itamd-wyrazenie` (wyrażenia). Atrybuty `slownik=` i `ustawienia=` wskazują słownik i ustawienia, z którymi przykład jest sprawdzany. Atrybuty widać tylko w pliku źródłowym podręcznika; w widoku czytelnika są niewidoczne. Dzięki temu każdy przykład w podręczniku jest sprawdzony na implementacji. Przykłady opisują wymyśloną dziedzinę: katalog usług z planami `Basic`, `Standard` i `Premium` oraz dodatkami (dostawa ekspresowa, pakowanie na prezent, ubezpieczenie paczki).

---

## 1. Cel i model źródło → egzemplarz

### 1.1 Cel

ITA-MD pozwala utrzymywać **jeden kanoniczny tekst** (np. regulamin, cennik albo katalog usług) dla wielu konfiguracji. W tekście źródłowym autor zaznacza, w jakiej konfiguracji ma zastosowanie blok tekstu, wiersz tabeli albo fragment zdania. Narzędzie, które zna konfigurację, wytwarza z tego tekstu **egzemplarz**: dokument dla jednej konfiguracji.

### 1.2 Model

Plik `.md` z dyrektywami jest **źródłem**, tak jak kod źródłowy programu. Egzemplarz jest wynikiem **kompilacji** źródła dla jednego **zestawu faktów** (np. plan `Standard`, dostawa ekspresowa wykupiona, bez ubezpieczenia).

```text
źródło (.md + dyrektywy)  +  zestaw faktów (JSON)  ──kompilator──►  egzemplarz (.md)  ──►  scalenie pól, PDF, DOCX
          ▲                         ▲
   ustawienia projektu (itamd.json): zaślepki, poziomy, stałe
   słownik faktów projektu (itamd-vocabulary.json albo itamd-slownik.json): jakie fakty istnieją i jakiego są typu
```

Kompilacja jest **deterministyczna**: to samo źródło, te same ustawienia i ten sam zestaw faktów dają zawsze bajtowo ten sam egzemplarz. Kompilacja **nie** wypełnia pól (np. `{{order.number}}`), nie liczy kwot i nie dołącza innych plików. To zadania narzędzi projektu, wykonywane po kompilacji.

### 1.3 Związek z konwencją notatek roboczych

ITA-MD rozszerza dialekt Markdown narzędzi md-files, w którym plik `.md` jest źródłem, a dokument wynikowy jest egzemplarzem (README projektu md-files, „Source vs deliverable”). W tym dialekcie **notatka robocza** to cytat, którego pierwsza linia zaczyna się od emoji, zwykle z etykietą:

```markdown
> 📝 **[WORKING NOTE]** sprawdzić ceny z działem sprzedaży
```

Narzędzia md-files pokazują notatki w przeglądarce i usuwają je z dokumentów wynikowych (md2docx domyślnie, md2html z opcją `--strip-notes`).

**Linia dyrektywy blokowej ITA-MD jest notatką roboczą z emoji 🔀** (U+1F500, „shuffle”). Dzięki temu:

- narzędzie, które nie zna ITA-MD, ale zna notatki, i tak nie przeniesie linii dyrektywy do dokumentu wynikowego;
- przeglądarka bez obsługi ITA-MD pokaże linię dyrektywy jako widoczny cytat, więc autor widzi warunek;
- emoji 🔀 jest zastrzeżone: cytat zaczynający się od 🔀 MUSI być poprawną linią dyrektywy (błąd IMD-004).

**Rozpoznawanie notatek (md-files od 0.4.0).** Notatką jest cytat, którego pierwsza linia po `>` zaczyna się od **emoji**: znaku z bloków symboli i piktogramów Unicode (U+1F000–U+1FAFF, U+2600–U+27BF, U+2300–U+23FF, U+2B00–U+2BFF oraz kilku pojedynczych znaków, np. ℹ). Litery dowolnego alfabetu, cudzysłowy, myślniki, wielokropek i strzałki nie są emoji, więc cytat `> „Cytat…”` albo `> Łukasz …` jest zwykłym cytatem i zostaje w dokumencie.

### 1.4 Czego ITA-MD nie robi

- Nie ma zmiennych, pętli, dołączania plików ani obliczeń.
- Nie wypełnia pól `{{…}}`: scalenie wartości odbywa się zawsze **po** kompilacji, więc pole w zaślepionej jednostce znika razem z nią.
- Nie zastępuje słownika faktów ani ustawień projektu: standard określa składnię i znaczenie, a jakie fakty, poziomy i zaślepki istnieją, decyduje projekt (rozdziały 10 i 11).

---

## 2. Numeracja i wersjonowanie standardu

### 2.1 Numer wersji

Standard ma numer **ITA-MD MAJOR.MINOR**.

| Część | Kiedy rośnie | Skutek dla źródeł |
|---|---|---|
| **MAJOR** | zmiana składni albo znaczenia istniejącej dyrektywy, opcji lub reguły | źródła wymagają **migracji** (z instrukcją w dzienniku zmian) |
| **MINOR** | nowe słowo kluczowe, nowa opcja albo nowa możliwość | istniejące źródła działają; to, co wymaga deklaracji projektu, opisuje rozdział 20 |

Poprawki redakcyjne podręcznika, które nie zmieniają znaczenia, nie zmieniają numeru; dziennik zmian zapisuje je z datą.

### 2.2 Zgodność wsteczna

- Źródło zgodne z ITA-MD 1.x jest zgodne w każdej wersji 1.y, gdzie y ≥ x; rozdział 20.1 mówi, co projekt deklaruje w pliku ustawień przy przejściu na 1.2.
- Narzędzie obsługujące 1.y przyjmuje źródła, słowniki i ustawienia 1.x.
- Źródło używające możliwości z 1.y w narzędziu 1.x daje błędy (np. IMD-002 przy nowym słowie kluczowym). Kompilator zatrzymuje się (rozdział 15), więc starsze narzędzie nigdy nie wytworzy błędnego egzemplarza po cichu.

### 2.3 Deklaracja wersji

- **Projekt** deklaruje wersję w pliku słownika faktów i w pliku ustawień: `"standard": "ITA-MD 1.2"` (rozdziały 10 i 11). Słownik z inną wersją główną (MAJOR) daje błąd IMD-502. Pliki z `"ITA-MD 1.0"`, `"ITA-MD 1.1"` i `"ITA-MD 1.2"` są przyjmowane (ta sama wersja główna).
- **Narzędzia** deklarują obsługiwaną wersję: `md_core::itamd::STANDARD` w md-files. Każda implementacja (np. generator dokumentów innego projektu) MUSI deklarować wersję, którą realizuje.

### 2.4 Dziennik zmian

Zmiany standardu zapisują [CHANGELOG.md](CHANGELOG.md) (po angielsku) i [CHANGELOG.pl.md](CHANGELOG.pl.md) (po polsku) w tym katalogu. Są one **odrębne** od dziennika zmian narzędzi md-files: wersja md-files (np. 0.7.0) i wersja standardu (ITA-MD 1.2) zmieniają się niezależnie.

### 2.5 Historia

| Wersja | Data | Opis |
|---|---|---|
| prowizoryczna (bez numeru) | 2026-10-12 | Znaczniki w komentarzach HTML (`<!-- @if … -->`). Wycofane; migracja w rozdziale 20.3. |
| **ITA-MD 1.0** | 2026-10-12 | Dyrektywy `⟦…⟧` oparte na konwencji notatek roboczych; polskie słowa kluczowe. |
| **ITA-MD 1.1** | 2026-11-29 | Kotwice jednostek `{#id}`, odnośniki wewnętrzne `[tekst](#id)`, tekst bez kotwic i odnośników (`plain`), błąd IMD-801. |
| **ITA-MD 1.2** | 2026-12-15 | Angielskie słowa kluczowe równoważne polskim; plik ustawień `itamd.json` (zaślepki, poziomy, stałe); stała = identyfikator od wielkiej litery; słownik z kluczami po polsku albo po angielsku; błędy IMD-308 i IMD-507. |

---

## 3. Poziomy zgodności

Standard rozróżnia trzy role. Jedno narzędzie może pełnić kilka z nich (mdread jest przeglądarką i, w podglądzie dla profilu, kompilatorem).

### 3.1 Autor (źródło zgodne)

Źródło jest **zgodne** z ITA-MD 1.2, gdy sprawdzenie (np. `md_core::itamd::check_with`) z ustawieniami i słownikiem projektu nie zgłasza żadnego błędu. Źródło POWINNO być także w **postaci kanonicznej** (bez ostrzeżeń IMD-005) i POWINNO należeć do projektu, który ma słownik faktów (rozdział 11), a gdy używa poziomów, także plik ustawień (rozdział 10).

### 3.2 Przeglądarka i konwerter bez kompilacji

Przeglądarka (np. mdread, md2html bez opcji):

- MUSI pomijać dyrektywy w blokach kodu, fragmentach kodu i komentarzach HTML (4.9);
- MUSI pokazywać **wszystkie** gałęzie i NIE MOŻE domyślnie oceniać warunków ani ukrywać tekstu;
- MUSI pokazywać dyrektywy tak, by czytelnik je rozpoznał (dosłownie albo jako oznaczenia);
- POWINNA zgłaszać diagnostyki z kodami z katalogu (rozdział 16);
- MOŻE pozwalać ukryć oznaczenia dyrektyw (tekst wszystkich gałęzi zostaje widoczny);
- MOŻE oferować podgląd skompilowany dla zestawu faktów; w tym trybie jest kompilatorem (3.3).

Konwerter bez kompilacji (md2html `--strip-notes`, md2docx bez `--itamd-profile`) wytwarza dokument ze źródła, ale go nie kompiluje. Taki konwerter:

- MUSI usuwać linie dyrektyw blokowych (z jedną pustą linią po każdej) oraz dyrektywy w linii i wiersza, zachowując tekst **wszystkich** gałęzi;
- MUSI ostrzec, że plik jest źródłem, a nie egzemplarzem; narzędzia md-files piszą: `plik zawiera dyrektywy ITA-MD 1.2 — to źródło, nie egzemplarz; użyj kompilatora` (w interfejsie angielskim: `the file contains ITA-MD 1.2 directives — it is a source, not a deliverable; use a compiler`);
- NIE MOŻE przedstawiać wyniku jako egzemplarza (md2docx z `--final` odmawia konwersji, rozdział 19).

### 3.3 Kompilator

Kompilator:

- MUSI realizować pełną gramatykę (rozdział 5) w obu językach słów kluczowych i znaczenie (rozdziały 13–14), w tym kolejność przebiegów i brzmienia zaślepek (z ustawień albo domyślne, 13.2);
- MUSI czytać plik ustawień (rozdział 10) i słownik faktów (rozdział 11), jeżeli są dostępne;
- MUSI działać w trybie **fail closed** (rozdział 15): każdy błąd źródła, ustawień, słownika, zestawu faktów albo oceny zatrzymuje kompilację i nie powstaje żaden egzemplarz;
- MUSI być deterministyczny;
- MUSI zgłaszać problemy kodami z katalogu (rozdział 16) z numerem linii źródła;
- MUSI sprawdzić zestaw faktów ze słownikiem projektu, jeżeli słownik jest dostępny;
- MUSI zostawiać kotwice i odnośniki bez zmian, z wyjątkiem zaślepki, która nie ma kotwicy (rozdział 12);
- MOŻE wykonywać przetwarzanie właściwe projektowi przed kompilacją i po niej (np. wycięcie części dokumentu), o ile nie zmienia ono znaczenia dyrektyw.

---

## 4. Leksyka

### 4.1 Kodowanie

Źródło jest tekstem UTF-8. Znak BOM na początku pliku jest pomijany. Końce linii LF albo CRLF są równoważne; kompilator wytwarza egzemplarz z końcami LF. Słowa kluczowe zapisuje się w postaci znormalizowanej NFC (litera „Ż” jako jeden znak U+017B, nie „Z” z kropką łączącą).

### 4.2 Nawiasy

Dyrektywa zaczyna się znakiem `⟦` (U+27E6 MATHEMATICAL LEFT WHITE SQUARE BRACKET) i kończy znakiem `⟧` (U+27E7). Nawiasy:

- nie zagnieżdżają się: pierwszy `⟧` po `⟦` zamyka dyrektywę;
- muszą stać w tej samej linii (IMD-001);
- poza kodem występują **wyłącznie** jako dyrektywy. Samotny `⟧` to IMD-003, a `⟦` bez słowa kluczowego to IMD-002. Żeby napisać nawias w tekście, umieszcza się go we fragmencie kodu, np. `` `⟦` ``;
- znaki podobne (np. 〚 U+301A, [[ ]]) nie są nawiasami dyrektywy i zostają w tekście jako zwykłe znaki.

### 4.3 Słowa kluczowe w dwóch językach

Każde słowo kluczowe ma postać polską i angielską. Obie są **równoważne**: znaczą to samo i dają ten sam wynik kompilacji, także gdy w jednym dokumencie stoją oba języki.

| Polski | Angielski | Znaczenie | Wyrażenie | Opcje |
|---|---|---|---|---|
| `JEŻELI` | `IF` | początek warunku (pierwsza gałąź) | wymagane | blok: zaślepka |
| `ALBO JEŻELI` | `ELSE IF` | kolejna gałąź z warunkiem | wymagane | brak |
| `W PRZECIWNYM RAZIE` | `ELSE` | gałąź bez warunku, ostatnia | brak | brak |
| `KONIEC` | `END` | koniec warunku | brak | brak |
| `WIERSZ` | `ROW` | warunek wiersza tabeli | wymagane | zaślepka |
| `TABELA` | `TABLE` | projekcja kolumn tabeli | brak | kolumny (wymagana) |

Słowo kluczowe stoi bezpośrednio po `⟦`, wielkimi literami, polskie z polskimi znakami. Po nim jest spacja i wyrażenie albo od razu `⟧`. `⟦jeżeli …⟧`, `⟦JEZELI …⟧`, `⟦If …⟧` i `⟦JEŻELIx⟧` nie są dyrektywami (IMD-002).

Ten sam fragment w obu językach:

```markdown itamd id=pair-pl oczekuj=ok
> 🔀 ⟦JEŻELI express · zaślepka: numer⟧

4. **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.
> 🔀 ⟦KONIEC⟧


Zamówienie ⟦JEŻELI gift_wrap⟧zapakujemy na prezent⟦W PRZECIWNYM RAZIE⟧wyślemy w kartonie⟦KONIEC⟧.
```

```markdown itamd id=pair-en oczekuj=ok
> 🔀 ⟦IF express · stub: number⟧

4. **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.
> 🔀 ⟦END⟧


Zamówienie ⟦IF gift_wrap⟧zapakujemy na prezent⟦ELSE⟧wyślemy w kartonie⟦END⟧.
```

```json itamd-fakty id=f-pair
{"express": false, "gift_wrap": true}
```

Bez pliku ustawień zaślepka ma brzmienie domyślne w języku słowa kluczowego dyrektywy, która zaślepia (13.2): po polsku `Nie dotyczy.`, po angielsku `Not applicable.`.

```markdown itamd-egzemplarz zrodlo=pair-pl fakty=f-pair
4. Nie dotyczy.

Zamówienie zapakujemy na prezent.
```

```markdown itamd-egzemplarz zrodlo=pair-en fakty=f-pair
4. Not applicable.

Zamówienie zapakujemy na prezent.
```

Z plikiem ustawień, który określa brzmienie zaślepek (`set-full`, rozdział 10), oba źródła dają bajtowo ten sam egzemplarz:

```markdown itamd-egzemplarz zrodlo=pair-pl fakty=f-pair ustawienia=set-full
4. Usługa niedostępna w Twoim planie.

Zamówienie zapakujemy na prezent.
```

```markdown itamd-egzemplarz zrodlo=pair-en fakty=f-pair ustawienia=set-full
4. Usługa niedostępna w Twoim planie.

Zamówienie zapakujemy na prezent.
```

Pozostałe pary (`ALBO JEŻELI` = `ELSE IF`, `WIERSZ` = `ROW`, `TABELA` = `TABLE`, `zaślepka: tytuł` = `stub: title`, `zaślepka: brak` = `stub: none`, `kolumny: poziom` = `columns: level`):

```markdown itamd id=pair2-pl oczekuj=ok ustawienia=set-levels
> 🔀 ⟦TABELA · kolumny: poziom⟧

| Usługa | Basic | Standard | Premium |
|---|---|---|---|
| Zamówienia w cenie | 20 | 100 | bez limitu |
| Wsparcie telefoniczne | — | w dni robocze | całą dobę |

| Poz. | Dodatek | Opłata |
|---|---|---|
| ⟦WIERSZ insurance · zaślepka: tytuł⟧**1** | Ubezpieczenie paczki | 1% wartości |
| ⟦WIERSZ gift_wrap⟧**2** | Pakowanie na prezent | 2 € |

> 🔀 ⟦JEŻELI delivery == Courier · zaślepka: brak⟧

Kurier dzwoni przed doręczeniem.
> 🔀 ⟦ALBO JEŻELI delivery == Pickup⟧

Paczka czeka w punkcie odbioru siedem dni.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=pair2-en oczekuj=ok ustawienia=set-levels
> 🔀 ⟦TABLE · columns: level⟧

| Usługa | Basic | Standard | Premium |
|---|---|---|---|
| Zamówienia w cenie | 20 | 100 | bez limitu |
| Wsparcie telefoniczne | — | w dni robocze | całą dobę |

| Poz. | Dodatek | Opłata |
|---|---|---|
| ⟦ROW insurance · stub: title⟧**1** | Ubezpieczenie paczki | 1% wartości |
| ⟦ROW gift_wrap⟧**2** | Pakowanie na prezent | 2 € |

> 🔀 ⟦IF delivery == Courier · stub: none⟧

Kurier dzwoni przed doręczeniem.
> 🔀 ⟦ELSE IF delivery == Pickup⟧

Paczka czeka w punkcie odbioru siedem dni.
> 🔀 ⟦END⟧
```

```json itamd-fakty id=f-pair2
{"plan": "Standard", "insurance": false, "gift_wrap": false, "delivery": "Pickup"}
```

```markdown itamd-egzemplarz zrodlo=pair2-pl fakty=f-pair2 ustawienia=set-levels
| Usługa | Standard |
| --- | --- |
| Zamówienia w cenie | 100 |
| Wsparcie telefoniczne | w dni robocze |

| Poz. | Dodatek | Opłata |
|---|---|---|
| **1** | Ubezpieczenie paczki | nie dotyczy |

Paczka czeka w punkcie odbioru siedem dni.
```

```markdown itamd-egzemplarz zrodlo=pair2-en fakty=f-pair2 ustawienia=set-levels
| Usługa | Standard |
| --- | --- |
| Zamówienia w cenie | 100 |
| Wsparcie telefoniczne | w dni robocze |

| Poz. | Dodatek | Opłata |
|---|---|---|
| **1** | Ubezpieczenie paczki | not applicable |

Paczka czeka w punkcie odbioru siedem dni.
```

**Oba języki w jednym dokumencie** są dozwolone, także w jednym bloku. Zaślepka bloku ma język jego dyrektywy otwierającej (`IF` poniżej):

```markdown itamd id=mixed-doc oczekuj=ok
> 🔀 ⟦IF express⟧

4. **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.
> 🔀 ⟦KONIEC⟧


Zamówienie ⟦JEŻELI gift_wrap⟧zapakujemy na prezent⟦ELSE⟧wyślemy w kartonie⟦END⟧.
```

```markdown itamd-egzemplarz zrodlo=mixed-doc fakty=f-pair
4. Not applicable.

Zamówienie zapakujemy na prezent.
```

Zalecenie: jeden język słów kluczowych w dokumencie (reguła autorska 13).

### 4.4 Kropka środkowa

Opcje oddziela się od wyrażenia i od siebie **kropką środkową** „·” (U+00B7) otoczoną spacjami: ` · `. Inne znaki (•, ∙, ⋅, `|`, `;`, `,`) nie są separatorem: trafiają do wyrażenia i dają błąd składni (IMD-401) albo nieznaną opcję (IMD-006).

### 4.5 Opcje

Opcja ma postać `nazwa: wartość`. Są dwie opcje, każda w dwóch językach:

| Opcja (polski) | Opcja (angielski) | Wartości | Gdzie | Domyślnie |
|---|---|---|---|---|
| `zaślepka` | `stub` | `numer`, `tytuł`, `brak` = `number`, `title`, `none` | blokowe `JEŻELI`/`IF`, `WIERSZ`/`ROW` | blok: `numer`; wiersz: `brak` |
| `kolumny` | `columns` | `poziom` = `level` | `TABELA`/`TABLE` (wymagana) | — |

Opcje pisze się w języku słowa kluczowego dyrektywy. Opcja w innym języku działa, ale jest zapisem niekanonicznym (IMD-005 z postacią kanoniczną, 4.6).

### 4.6 Odstępy i postać kanoniczna

**Postać kanoniczna** to zapis z jedną spacją wszędzie tam, gdzie gramatyka ją przewiduje, i bez innych odstępów, z opcjami w języku słowa kluczowego:

- jedna spacja między słowem kluczowym a wyrażeniem, brak spacji przed `⟧`;
- ` · ` przed każdą opcją, `: ` w opcji;
- w wyrażeniu jedna spacja wokół operatorów, `, ` na liście, bez spacji wewnątrz nawiasów;
- nazwa i wartość opcji w tym samym języku co słowo kluczowe.

Wewnątrz nawiasów `⟦ ⟧` dodatkowe albo brakujące odstępy i opcje w drugim języku nie zmieniają znaczenia: dyrektywa działa, a narzędzie zgłasza ostrzeżenie IMD-005 z postacią kanoniczną. **Kształt linii dyrektywy blokowej** (4.7) jest natomiast ścisły: każde odstępstwo to błąd IMD-004.

```markdown itamd id=canon oczekuj=ok ustawienia=set-levels
> 🔀 ⟦JEŻELI plan >= Standard and not express · zaślepka: tytuł⟧

### 2a. Dostawa standardowa w planie
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=non-canon oczekuj=IMD-005
Dostawa ⟦JEŻELI  express⟧w 24 godziny⟦KONIEC ⟧.
```

```markdown itamd id=mixed-options oczekuj=IMD-005
> 🔀 ⟦JEŻELI express · stub: none⟧

Paczki ekspresowe wysyłamy tego samego dnia.
> 🔀 ⟦KONIEC⟧
```

### 4.7 Linia dyrektywy blokowej

Dyrektywa blokowa i dyrektywa tabeli stoją w osobnej linii o dokładnie takim kształcie:

```text
<wcięcie>> 🔀 ⟦…⟧
```

- `<wcięcie>`: zero albo więcej **spacji** (tabulator to IMD-004). Wcięcie umieszcza dyrektywę w tym samym miejscu struktury dokumentu co treść, której dotyczy (np. w punkcie listy).
- `>`, potem **dokładnie jedna spacja**, potem 🔀 (U+1F500, **bez** selektora wariantu U+FE0F), potem **dokładnie jedna spacja**, potem **jedna** dyrektywa.
- Po dyrektywie mogą stać tylko białe znaki.

Przykłady błędnych linii (każda daje IMD-004):

```markdown itamd id=line-two-spaces oczekuj=IMD-004
> 🔀 ⟦JEŻELI express · zaślepka: brak⟧

Treść zależna od dostawy ekspresowej.
>  🔀 ⟦KONIEC⟧
```

```markdown itamd id=line-no-space oczekuj=IMD-004
> 🔀 ⟦JEŻELI express · zaślepka: brak⟧

Treść zależna od dostawy ekspresowej.
> 🔀⟦KONIEC⟧
```

```markdown itamd id=line-fe0f oczekuj=IMD-004
> 🔀 ⟦JEŻELI express · zaślepka: brak⟧

Treść zależna od dostawy ekspresowej.
> 🔀️ ⟦KONIEC⟧
```

```markdown itamd id=line-text-after oczekuj=IMD-004
> 🔀 ⟦KONIEC⟧ koniec bloku dostawy
```

```markdown itamd id=line-no-directive oczekuj=IMD-004
> 🔀 tu miała być dyrektywa
```

Gdy dyrektywa w błędnej linii jest czytelna (problem dotyczy tylko odstępów, wcięcia albo U+FE0F), narzędzia rozpoznają ją dalej, żeby błąd nie wywołał lawiny kolejnych, ale źródło jest niezgodne.

### 4.8 Obowiązkowa pusta linia

Po każdej linii dyrektywy blokowej i dyrektywy tabeli MUSI stać pusta linia (IMD-105). Z dwóch powodów:

1. W Markdown linia bez odstępu po cytacie zostałaby wciągnięta do cytatu (tzw. leniwa kontynuacja), więc treść stałaby się częścią notatki.
2. Kompilator i konwertery usuwają **linię dyrektywy razem z jedną pustą linią po niej**. Dzięki temu tekst wynikowy ma dokładnie taki układ, jaki miałoby źródło napisane bez dyrektyw.

Konsekwencja dla Ciebie jako autora: gdy `⟦KONIEC⟧` stoi bezpośrednio pod treścią, a po bloku ma zostać pusta linia, po linii `⟦KONIEC⟧` piszesz **dwie** puste linie.

```markdown itamd id=blank-line oczekuj=ok
Przed blokiem.

> 🔀 ⟦JEŻELI gift_wrap⟧

6. **Pakowanie na prezent.** Zamówienie pakujemy w papier ozdobny.
> 🔀 ⟦KONIEC⟧


Po bloku.
```

Po usunięciu dyrektyw:

```markdown itamd-bez-dyrektyw zrodlo=blank-line
Przed blokiem.

6. **Pakowanie na prezent.** Zamówienie pakujemy w papier ozdobny.

Po bloku.
```

Bez pustej linii:

```markdown itamd id=no-blank-line oczekuj=IMD-105
> 🔀 ⟦JEŻELI gift_wrap⟧
6. **Pakowanie na prezent.** Zamówienie pakujemy w papier ozdobny.
> 🔀 ⟦KONIEC⟧
```

### 4.9 Gdzie dyrektywy nie obowiązują

Dyrektyw nie ma w **blokach kodu** (ogrodzonych i wciętych), we **fragmentach kodu** (`` `…` ``) ani w **komentarzach HTML**. O tym, co jest kodem, rozstrzyga parser Markdown (CommonMark z rozszerzeniami GFM), a nie wygląd linii. Dzięki temu dokument może pokazywać dyrektywy jako przykłady, tak jak ten podręcznik.

````markdown itamd id=code oczekuj=ok
Dyrektywę zamknięcia zapisuje się jako `⟦KONIEC⟧` albo `⟦END⟧`.

```markdown
> 🔀 ⟦JEŻELI plan >= Premium⟧
```

<!-- ⟦JEŻELI to tylko komentarz⟧ -->
````

---

## 5. Gramatyka

### 5.1 Notacja

EBNF: `=` definicja, `,` następstwo, `|` alternatywa, `[ … ]` opcjonalnie, `{ … }` zero albo więcej razy, `"…"` tekst dosłowny, `(* … *)` komentarz.

### 5.2 Dokument i linie

```text
źródło              = { linia } ;
linia               = linia-kodu | linia-blokowa | linia-tekstu ;
                      (* linia-kodu: linia w bloku kodu albo w blokowym komentarzu HTML; dyrektyw w niej nie ma *)

linia-blokowa       = wcięcie , ">" , " " , EMOJI , " " , dyrektywa-blokowa , { biały } ;
wcięcie             = { " " } ;
EMOJI               = ? znak U+1F500 ? ;
dyrektywa-blokowa   = "⟦" , ( jeżeli-blokowe | albo-jeżeli | w-przeciwnym-razie | koniec | tabela ) , "⟧" ;
jeżeli-blokowe      = ( "JEŻELI" , " " , wyrażenie , [ " · " , zaślepka-pl ]
                      | "IF" , " " , wyrażenie , [ " · " , zaślepka-en ] ) ;
albo-jeżeli         = ( "ALBO JEŻELI" | "ELSE IF" ) , " " , wyrażenie ;
w-przeciwnym-razie  = "W PRZECIWNYM RAZIE" | "ELSE" ;
koniec              = "KONIEC" | "END" ;
tabela              = "TABELA" , " · " , "kolumny: poziom"
                    | "TABLE" , " · " , "columns: level" ;

linia-tekstu        = { znak | dyrektywa-w-linii | dyrektywa-wiersza } ;
                      (* poza fragmentami kodu i komentarzami HTML *)
dyrektywa-w-linii   = "⟦" , ( ( "JEŻELI" | "IF" ) , " " , wyrażenie
                            | ( "ALBO JEŻELI" | "ELSE IF" ) , " " , wyrażenie
                            | "W PRZECIWNYM RAZIE" | "ELSE"
                            | "KONIEC" | "END" ) , "⟧" ;
dyrektywa-wiersza   = "⟦" , ( "WIERSZ" , " " , wyrażenie , [ " · " , zaślepka-pl ]
                            | "ROW" , " " , wyrażenie , [ " · " , zaślepka-en ] ) , "⟧" ;
zaślepka-pl         = "zaślepka: " , ( "numer" | "tytuł" | "brak" ) ;
zaślepka-en         = "stub: " , ( "number" | "title" | "none" ) ;
znak                = ? dowolny znak poza "⟦" i "⟧" ? ;
biały               = " " | ? tabulator ? ;
```

Gramatyka opisuje postać kanoniczną. Odstępy wewnątrz nawiasów i opcje w drugim języku podlegają regule z 4.6. Kotwice i odnośniki (rozdział 12) są zwykłym tekstem linii.

### 5.3 Wyrażenie

```text
wyrażenie     = alternatywa ;
alternatywa   = koniunkcja , { "or" , koniunkcja } ;
koniunkcja    = negacja , { "and" , negacja } ;
negacja       = "not" , negacja | porównanie ;
porównanie    = składnik , [ operator , składnik | "in" , lista | "not" , "in" , lista ] ;
operator      = "==" | "!=" | "<" | "<=" | ">" | ">=" ;
składnik      = fakt | stała | "True" | "False" | "(" , wyrażenie , ")" ;
lista         = "[" , stała , { "," , stała } , "]" ;

fakt          = ( mała-litera | "_" ) , { litera | cyfra | "_" } ;   (* np. plan, gift_wrap *)
stała         = wielka-litera , { litera | cyfra | "_" } ;         (* np. Premium, Courier; poza True i False *)
litera        = wielka-litera | mała-litera ;
wielka-litera = "A" … "Z" ;
mała-litera   = "a" … "z" ;                                         (* bez liter z polskimi znakami *)
cyfra         = "0" … "9" ;
```

Słowa wyrażenia (`and`, `or`, `not`, `in`, `True`, `False`) pisze się dokładnie tak, w obu językach słów kluczowych. Identyfikator zaczynający się **wielką literą** jest **stałą**, nigdy faktem; zaczynający się małą literą albo `_` jest **faktem**. Standard nie ma wbudowanej listy stałych: dozwolone stałe projekt może wymienić w pliku ustawień (10.4), a wartości poziomów i faktów wyliczeniowych są stałymi znanymi z ustawień i słownika.

### 5.4 Reguły, których EBNF nie wyraża

| Reguła | Kod przy naruszeniu |
|---|---|
| Po linii dyrektywy blokowej albo tabeli stoi pusta linia | IMD-105 |
| `JEŻELI` blokowe ma swoje `KONIEC`; `ALBO JEŻELI` i `W PRZECIWNYM RAZIE` stoją wewnątrz bloku, `W PRZECIWNYM RAZIE` jest ostatnią gałęzią (tak samo angielskie odpowiedniki) | IMD-101…104 |
| Linie jednego bloku mają to samo wcięcie | IMD-106 (ostrzeżenie) |
| Dyrektywy w linii są zrównoważone w obrębie linii i w obrębie jednej komórki tabeli | IMD-201…205 |
| `WIERSZ` stoi na samym początku pierwszej komórki wiersza danych tabeli; jeden na wiersz | IMD-301, IMD-302 |
| `TABELA` stoi w linii blokowej i po niej (po pustych liniach) zaczyna się tabela z wartościami poziomów w nagłówku; poziomy są zdefiniowane w ustawieniach | IMD-303, IMD-304, IMD-307, IMD-308 |
| Każdy fakt należy do słownika faktów projektu | IMD-402 |
| Porównania kolejności tylko między wartościami poziomów | IMD-403 |
| Ta sama kotwica występuje w źródle tylko raz, z wyjątkiem wzajemnie wyłącznych gałęzi jednego bloku | IMD-801 |
| Blok z zaślepką `numer` albo `tytuł` zaczyna się od jednostki z oznaczeniem i obejmuje jedną jednostkę | IMD-601, IMD-602 |

---

## 6. Dyrektywy

Przykłady w tym rozdziale używają polskich słów kluczowych; angielskie działają tak samo (4.3).

### 6.1 Dyrektywa blokowa

Obejmuje linie między liniami dyrektyw. Gałęzie: `JEŻELI` (pierwsza), dowolnie wiele `ALBO JEŻELI`, opcjonalnie `W PRZECIWNYM RAZIE` (ostatnia), zawsze `KONIEC`.

```markdown itamd id=block oczekuj=ok ustawienia=set-levels
> 🔀 ⟦JEŻELI plan >= Standard⟧

6. **Wsparcie priorytetowe.** Zgłoszenia obsługujemy w ciągu jednego dnia roboczego.
> 🔀 ⟦KONIEC⟧
```

Egzemplarz dla planu `Standard` i dla planu `Basic`:

```json itamd-fakty id=f-standard
{"plan": "Standard", "express": false}
```

```json itamd-fakty id=f-basic
{"plan": "Basic", "express": false}
```

```markdown itamd-egzemplarz zrodlo=block fakty=f-standard ustawienia=set-levels
6. **Wsparcie priorytetowe.** Zgłoszenia obsługujemy w ciągu jednego dnia roboczego.
```

```markdown itamd-egzemplarz zrodlo=block fakty=f-basic ustawienia=set-levels
6. Nie dotyczy.
```

Z gałęziami:

```markdown itamd id=block-branches oczekuj=ok
> 🔀 ⟦JEŻELI plan == Premium⟧

3. Zgłoszenia przyjmuje opiekun klienta, także telefonicznie.
> 🔀 ⟦ALBO JEŻELI plan == Standard⟧

3. Zgłoszenia przyjmujemy telefonicznie w dni robocze.
> 🔀 ⟦W PRZECIWNYM RAZIE⟧

3. Zgłoszenia przyjmujemy wyłącznie przez formularz.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd-egzemplarz zrodlo=block-branches fakty=f-standard
3. Zgłoszenia przyjmujemy telefonicznie w dni robocze.
```

```markdown itamd-egzemplarz zrodlo=block-branches fakty=f-basic
3. Zgłoszenia przyjmujemy wyłącznie przez formularz.
```

Błędy:

```markdown itamd id=block-no-end oczekuj=IMD-101
> 🔀 ⟦JEŻELI express⟧

6. **Dostawa ekspresowa.** Wysyłka w dniu zamówienia.
```

```markdown itamd id=end-without-if oczekuj=IMD-102
6. **Dostawa ekspresowa.** Wysyłka w dniu zamówienia.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=elseif-outside oczekuj=IMD-103
> 🔀 ⟦ALBO JEŻELI plan == Standard⟧

3. Zgłoszenia telefoniczne.
```

```markdown itamd id=branch-after-else oczekuj=IMD-104
> 🔀 ⟦JEŻELI plan == Premium⟧

3. Opiekun klienta.
> 🔀 ⟦W PRZECIWNYM RAZIE⟧

3. Formularz.
> 🔀 ⟦ALBO JEŻELI plan == Standard⟧

Telefon w dni robocze.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=indent-differs oczekuj=IMD-106
> 🔀 ⟦JEŻELI gift_wrap · zaślepka: brak⟧

1. Pakowanie na prezent.
   > 🔀 ⟦KONIEC⟧
```

### 6.2 Dyrektywa w linii

Obejmuje fragment tekstu w jednej linii albo w jednej komórce tabeli. Gałąź, której warunek jest fałszywy, znika bez śladu (dyrektywa w linii nie ma zaślepki).

```markdown itamd id=inline oczekuj=ok ustawienia=set-levels
Wsparcie obejmuje ⟦JEŻELI plan >= Standard⟧formularz i telefon⟦W PRZECIWNYM RAZIE⟧formularz⟦KONIEC⟧.
```

```markdown itamd-egzemplarz zrodlo=inline fakty=f-standard ustawienia=set-levels
Wsparcie obejmuje formularz i telefon.
```

```markdown itamd-egzemplarz zrodlo=inline fakty=f-basic ustawienia=set-levels
Wsparcie obejmuje formularz.
```

Łańcuch gałęzi i zagnieżdżenie:

```markdown itamd id=inline-chain oczekuj=ok
Użytkownicy: ⟦JEŻELI plan == Basic⟧**1** konto⟦ALBO JEŻELI plan == Standard⟧**5** kont⟦W PRZECIWNYM RAZIE⟧bez limitu kont⟦JEŻELI express⟧ (w tym konto magazynu ekspresowego)⟦KONIEC⟧⟦KONIEC⟧.
```

```json itamd-fakty id=f-premium
{"plan": "Premium", "express": true}
```

```markdown itamd-egzemplarz zrodlo=inline-chain fakty=f-standard
Użytkownicy: **5** kont.
```

```markdown itamd-egzemplarz zrodlo=inline-chain fakty=f-premium
Użytkownicy: bez limitu kont (w tym konto magazynu ekspresowego).
```

Błędy:

```markdown itamd id=inline-no-end oczekuj=IMD-201
Dostawa ⟦JEŻELI express⟧obejmuje kuriera.
```

```markdown itamd id=inline-end-without oczekuj=IMD-202
Dostawa obejmuje kuriera⟦KONIEC⟧.
```

```markdown itamd id=inline-else-without oczekuj=IMD-203
Paczkę odbierasz ⟦W PRZECIWNYM RAZIE⟧w punkcie.
```

```markdown itamd id=inline-after-else oczekuj=IMD-204
Kontakt: ⟦JEŻELI plan == Premium⟧opiekun⟦W PRZECIWNYM RAZIE⟧formularz⟦ALBO JEŻELI plan == Standard⟧telefon⟦KONIEC⟧.
```

```markdown itamd id=inline-stub oczekuj=IMD-008
Dostawa kurierem⟦JEŻELI express · zaślepka: brak⟧ ekspresowym⟦KONIEC⟧.
```

```markdown itamd id=inline-cells oczekuj=IMD-205
| Usługa | Opis | Uwagi |
|---|---|---|
| Dostawa | ⟦JEŻELI express⟧ekspresowa | w 24 godziny⟦KONIEC⟧ |
```

Dyrektywa w linii **nie przechodzi do następnej linii**: każda linia jest zrównoważona sama w sobie. Akapit złożony z kilku linii wymaga osobnej dyrektywy w każdej linii albo dyrektywy blokowej.

### 6.3 Dyrektywa wiersza

Stoi na **samym początku pierwszej komórki** wiersza danych tabeli GFM. Wiersz zaczyna się od `|`. Gdy warunek jest fałszywy, wiersz znika (domyślnie), albo zostaje z zaślepką w komórce (`zaślepka: numer`, `zaślepka: tytuł`, rozdział 13.3).

```markdown itamd id=row oczekuj=ok
| Poz. | Dodatek | Opłata |
|---|---|---|
| ⟦WIERSZ gift_wrap · zaślepka: numer⟧**5.1** | Pakowanie na prezent | **2 €** |
| ⟦WIERSZ insurance · zaślepka: tytuł⟧**5.2** | Ubezpieczenie paczki | **1%** wartości |
| ⟦WIERSZ insurance⟧**5.3** | Ubezpieczenie, kolejna paczka | **0,5%** wartości |
```

```json itamd-fakty id=f-no-extras
{"gift_wrap": false, "insurance": false}
```

```markdown itamd-egzemplarz zrodlo=row fakty=f-no-extras
| Poz. | Dodatek | Opłata |
|---|---|---|
| **5.1** | nie dotyczy |  |
| **5.2** | Ubezpieczenie paczki | nie dotyczy |
```

Błędy:

```markdown itamd id=row-second-cell oczekuj=IMD-301
| Poz. | Dodatek |
|---|---|
| **5.1** | ⟦WIERSZ gift_wrap⟧Pakowanie na prezent |
```

```markdown itamd id=row-not-at-start oczekuj=IMD-301
| Poz. | Dodatek |
|---|---|
| **5.1** ⟦WIERSZ gift_wrap⟧ | Pakowanie na prezent |
```

```markdown itamd id=row-header oczekuj=IMD-301
| ⟦WIERSZ gift_wrap⟧Poz. | Dodatek |
|---|---|
| **5.1** | Pakowanie na prezent |
```

```markdown itamd id=row-outside-table oczekuj=IMD-301
⟦WIERSZ gift_wrap⟧Pakowanie na prezent.
```

```markdown itamd id=row-two oczekuj=IMD-302
| Poz. | Dodatek |
|---|---|
| ⟦WIERSZ gift_wrap⟧⟦WIERSZ insurance⟧**5** | Dodatki |
```

```markdown itamd id=row-block-line oczekuj=IMD-306
> 🔀 ⟦WIERSZ gift_wrap⟧

| Poz. | Dodatek |
|---|---|
| **5.1** | Pakowanie na prezent |
```

```markdown itamd id=row-no-expression oczekuj=IMD-010
| Poz. | Dodatek |
|---|---|
| ⟦WIERSZ · zaślepka: numer⟧**5.1** | Pakowanie na prezent |
```

### 6.4 Dyrektywa tabeli

`> 🔀 ⟦TABELA · kolumny: poziom⟧` przed tabelą, której nagłówek nazywa poziomy zdefiniowane w pliku ustawień (10.3). W egzemplarzu zostaje kolumna pierwsza, kolumny bez wartości poziomu i kolumna poziomu konfiguracji (fakt poziomu z ustawień, tu `plan`). Wiersze z pustą komórką poziomu („—”) znikają (13.4).

```markdown itamd id=table oczekuj=ok ustawienia=set-levels
> 🔀 ⟦TABELA · kolumny: poziom⟧

| Wymiar | Basic | Standard | Premium |
|---|---|---|---|
| Zgłoszenia | formularz | formularz i telefon | opiekun klienta |
| Raport miesięczny | — | — | w cenie |
```

```markdown itamd-egzemplarz zrodlo=table fakty=f-standard ustawienia=set-levels
| Wymiar | Standard |
| --- | --- |
| Zgłoszenia | formularz i telefon |
```

```markdown itamd-egzemplarz zrodlo=table fakty=f-premium ustawienia=set-levels
| Wymiar | Premium |
| --- | --- |
| Zgłoszenia | opiekun klienta |
| Raport miesięczny | w cenie |
```

Błędy:

```markdown itamd id=table-inline oczekuj=IMD-303 ustawienia=set-levels
Tabela poniżej ⟦TABELA · kolumny: poziom⟧ dotyczy planów.
```

```markdown itamd id=table-no-table oczekuj=IMD-304 ustawienia=set-levels
> 🔀 ⟦TABELA · kolumny: poziom⟧

Tu miała być tabela.
```

```markdown itamd id=table-no-option oczekuj=IMD-305 ustawienia=set-levels
> 🔀 ⟦TABELA⟧

| Wymiar | Basic | Standard |
|---|---|---|
| Zgłoszenia | formularz | telefon |
```

```markdown itamd id=table-no-level-columns oczekuj=IMD-307 ustawienia=set-levels
> 🔀 ⟦TABELA · kolumny: poziom⟧

| Wymiar | Opis |
|---|---|
| Zgłoszenia | formularz |
```

Bez pliku ustawień z poziomami dyrektywa tabeli nie ma czego projektować (IMD-308):

```markdown itamd id=table-no-levels oczekuj=IMD-308
> 🔀 ⟦TABELA · kolumny: poziom⟧

| Wymiar | Basic | Standard | Premium |
|---|---|---|---|
| Zgłoszenia | formularz | formularz i telefon | opiekun klienta |
```

### 6.5 Błędy wspólne dla wszystkich dyrektyw

```markdown itamd id=unclosed oczekuj=IMD-001
Zakres określa cennik⟦JEŻELI express, a terminy regulamin.
```

```markdown itamd id=keyword-case oczekuj=IMD-002,IMD-202
Zakres ⟦jeżeli express⟧i terminy⟦KONIEC⟧ określa cennik.
```

```markdown itamd id=keyword-case-en oczekuj=IMD-002,IMD-202
Zakres ⟦If express⟧i terminy⟦END⟧ określa cennik.
```

```markdown itamd id=lone-bracket oczekuj=IMD-003
Opłata ⟧ w tekście.
```

```markdown itamd id=unknown-option oczekuj=IMD-006
> 🔀 ⟦JEŻELI express · kolor: zielony⟧

1. Dostawa ekspresowa.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=unknown-value oczekuj=IMD-007
> 🔀 ⟦JEŻELI express · zaślepka: tytul⟧

1. Dostawa ekspresowa.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=option-not-here oczekuj=IMD-008
> 🔀 ⟦JEŻELI plan == Premium⟧

3. Opiekun klienta.
> 🔀 ⟦ALBO JEŻELI plan == Standard · zaślepka: numer⟧

3. Telefon w dni robocze.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=option-twice oczekuj=IMD-009
> 🔀 ⟦JEŻELI express · zaślepka: numer · zaślepka: brak⟧

1. Dostawa ekspresowa.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=no-expression oczekuj=IMD-010
> 🔀 ⟦JEŻELI⟧

1. Dostawa ekspresowa.
> 🔀 ⟦KONIEC⟧
```

```markdown itamd id=superfluous-expression oczekuj=IMD-011
> 🔀 ⟦JEŻELI express⟧

1. Dostawa ekspresowa.
> 🔀 ⟦KONIEC express⟧
```

---

## 7. Zagnieżdżanie

- Bloki zagnieżdżają się bez ograniczeń. Blok wewnętrzny leży w całości w jednej gałęzi bloku zewnętrznego.
- W bloku mogą stać dyrektywy w linii, wiersza i tabeli.
- Dyrektywy w linii zagnieżdżają się w obrębie linii (przykład w 6.2).
- Linie jednego bloku POWINNY mieć to samo wcięcie (IMD-106). Wcięcie wskazuje miejsce bloku w strukturze dokumentu (lista, punkt, poziom zagłębienia).
- Blok nie zaczyna się i nie kończy wewnątrz tabeli: linia dyrektywy między wierszami zakończyłaby tabelę (rozdział 8).

```markdown itamd id=nested oczekuj=ok ustawienia=set-levels
> 🔀 ⟦JEŻELI express⟧

## 4. Dostawa ekspresowa: cennik

| Strefa | Opłata |
|---|---:|
| Miasto | 5 € |
| ⟦WIERSZ insurance⟧Miasto z ubezpieczeniem | 7 € |

> 🔀 ⟦JEŻELI gift_wrap · zaślepka: brak⟧

**Paczki prezentowe**⟦JEŻELI plan >= Standard⟧ (w planach Standard i Premium bez dopłaty)⟦KONIEC⟧: pakujemy je w dniu zamówienia.
> 🔀 ⟦KONIEC⟧

> 🔀 ⟦KONIEC⟧
```

```json itamd-fakty id=f-nested
{"express": true, "insurance": false, "gift_wrap": true, "plan": "Premium"}
```

```markdown itamd-egzemplarz zrodlo=nested fakty=f-nested ustawienia=set-levels
## 4. Dostawa ekspresowa: cennik

| Strefa | Opłata |
|---|---:|
| Miasto | 5 € |

**Paczki prezentowe** (w planach Standard i Premium bez dopłaty): pakujemy je w dniu zamówienia.
```

---

## 8. Tabele GFM

**Dlaczego dyrektywa wiersza stoi w komórce.** Linia cytatu (a więc linia dyrektywy blokowej) między wierszami tabeli **kończy tabelę** w parserze GFM. Dalsze wiersze stają się zwykłym akapitem. Dlatego warunek wiersza zapisuje się wewnątrz pierwszej komórki, a nie w osobnej linii.

Poniższy przykład pokazuje skutek błędnego zapisu: „wiersz” `| Express | 5 € |` przestał być wierszem tabeli. Narzędzie zgłasza IMD-602, bo blok z domyślną zaślepką zaczyna się od akapitu, a nie od jednostki z oznaczeniem.

```markdown itamd id=block-in-table oczekuj=IMD-602
| Plan | Opłata |
|---|---|
| Basic | 10 € |
> 🔀 ⟦JEŻELI express⟧

| Express | 5 € |
> 🔀 ⟦KONIEC⟧
```

Reguły tabel:

- Dyrektywa wiersza stoi w wierszu **danych** (nie w nagłówku: wiersz nagłówka nie może zniknąć) i w **pierwszej** komórce, na samym jej początku. Wiersz zaczyna się od `|`.
- Jeden wiersz, jedna dyrektywa `WIERSZ`/`ROW`.
- Dyrektywy w linii w komórkach są dozwolone, ale każda grupa `⟦JEŻELI⟧ … ⟦KONIEC⟧` mieści się w jednej komórce (IMD-205), bo inaczej kompilacja usunęłaby separator `|`.
- Dyrektywa tabeli projektuje kolumny według nagłówka: kolumna jest kolumną poziomu, gdy jej nagłówek zawiera wartość poziomu z ustawień jako osobne słowo (`**Premium** plus` tak, `PremiumPlus` nie).
- Wiersz zapisany przez kompilator ma postać `| a | b |` (komórki rozdzielone ` | `). Dotyczy to wierszy z zaślepką i tabel projektowanych przez `TABELA` (łącznie z wierszem wyrównania, np. `| --- | --: |`).

---

## 9. Wyrażenia

### 9.1 Wartości

| Składnik | Wartość |
|---|---|
| fakt logiczny | `true` albo `false` z zestawu faktów |
| fakt tekstowy (poziom, wyliczeniowy) | tekst z zestawu faktów; pusty tekst znaczy „nie ustawiono” |
| stała (`Premium`, `Courier`, …) | tekst równy swojej nazwie |
| `True`, `False` | prawda, fałsz |

Warunek jest spełniony, gdy jego wartość jest „prawdziwa”: `true` dla wartości logicznej, niepusty tekst dla tekstu. Fakt tekstowy sam w sobie (`⟦JEŻELI delivery⟧`) znaczy więc „ustawiony”.

### 9.2 Operatory i pierwszeństwo

| Pierwszeństwo | Operator | Znaczenie | Przeglądarka pokazuje |
|---|---|---|---|
| 1 (najsłabsze) | `or` | alternatywa | „lub” (po angielsku „or”) |
| 2 | `and` | koniunkcja | „i” („and”) |
| 3 | `not` | negacja | „nie” („not”) |
| 4 | `==`, `!=` | równość, różność (wartości różnych rodzajów są różne; nigdy błąd) | `=`, `≠` |
| 4 | `<`, `<=`, `>`, `>=` | kolejność, **wyłącznie między wartościami poziomów** z pliku ustawień (w przykładach `Basic` < `Standard` < `Premium`) | `<`, `≤`, `>`, `≥` |
| 4 | `in`, `not in` | przynależność do listy stałych | „w”, „nie w” („in”, „not in”) |

- `not plan == Basic` znaczy `not (plan == Basic)`.
- Porównania nie łączą się w łańcuch (`Basic < plan < Premium` to błąd); używa się `and`.
- Kolejność poziomów jest jawna (kolejność listy w ustawieniach), nie alfabetyczna. Porównanie kolejności innych wartości to błąd: statycznie IMD-403, podczas kompilacji IMD-604. Bez poziomów w ustawieniach każde porównanie kolejności to IMD-403.
- Wszystkie składniki `and` i `or` są oceniane (bez skracania), więc brak faktu jest błędem także wtedy, gdy wynik byłby już przesądzony.

### 9.3 Poprawne i błędne wyrażenia

Poprawne (każda linia to jedno wyrażenie w postaci kanonicznej):

```text itamd-wyrazenie oczekuj=ok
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

Błędne (IMD-401):

```text itamd-wyrazenie oczekuj=IMD-401
plan = Premium
express && gift_wrap
express || gift_wrap
!express
plan ≥ Standard
Basic < plan < Premium
plan == "Premium"
plan == 3
sposób_dostawy
express i gift_wrap
express AND gift_wrap
support in [Phone, plan]
(express or gift_wrap
```

Kontrole statyczne ze słownikiem faktów i ustawieniami:

```json itamd-slownik id=voc-expr ustawienia=set-levels
{
  "standard": "ITA-MD 1.2",
  "fakty": {
    "plan": {"typ": "poziom", "etykieta": "plan"},
    "express": {"typ": "logiczny", "etykieta": "dostawa ekspresowa"},
    "delivery": {"typ": "wyliczeniowy", "wartości": ["Courier", "Pickup"], "etykieta": "sposób dostawy"}
  }
}
```

```markdown itamd id=not-in-vocabulary oczekuj=IMD-402 slownik=voc-expr ustawienia=set-levels
Zamówienie pakujemy⟦JEŻELI gift_wrap⟧ na prezent⟦KONIEC⟧.
```

```markdown itamd id=order-outside-levels oczekuj=IMD-403 slownik=voc-expr ustawienia=set-levels
Dostawa⟦JEŻELI plan == Premium and delivery >= Courier⟧ bez opłaty⟦KONIEC⟧.
```

```markdown itamd id=outside-domain oczekuj=IMD-405 slownik=voc-expr ustawienia=set-levels
Dostawa⟦JEŻELI delivery == Premium⟧ bez opłaty⟦KONIEC⟧.
```

Bez poziomów w ustawieniach porównanie kolejności nie ma znaczenia:

```markdown itamd id=order-no-levels oczekuj=IMD-403
Telefon⟦JEŻELI plan >= Standard⟧ w cenie⟦KONIEC⟧.
```

Gdy znane są dozwolone stałe (z listy `stałe`/`constants` w ustawieniach, z poziomów i z wartości faktów wyliczeniowych słownika), narzędzie ostrzega przed stałą spoza tego zbioru; zwykle to literówka. Bez tej wiedzy ostrzeżenia nie ma.

```markdown itamd id=like-constant oczekuj=IMD-404 ustawienia=set-levels
Opiekun klienta⟦JEŻELI plan == Premuim⟧ w cenie⟦KONIEC⟧.
```

---

## 10. Plik ustawień `itamd.json`

### 10.1 Pojęcie

Standard nie zna żadnej dziedziny: nie ma wbudowanych poziomów, faktów ani brzmienia zaślepek dla konkretnego rodzaju dokumentów. To, co zależy od dziedziny, projekt opisuje w **pliku ustawień** `itamd.json`:

- **zaślepki**: zdanie, które zostaje po zaślepionym bloku, i tekst komórki zaślepionego wiersza (13.2);
- **poziomy**: uporządkowana lista wartości i fakt, który niesie poziom konfiguracji (porównania kolejności, `TABELA`);
- **stałe**: lista dozwolonych stałych (ostrzeżenie IMD-404).

Każdy klucz jest opcjonalny. Bez pliku obowiązują wartości domyślne (10.5).

### 10.2 Położenie

Narzędzia szukają pliku `itamd.json` tak jak słownika faktów: od katalogu dokumentu w górę; obowiązuje **pierwszy** znaleziony plik. Zwykle leży obok słownika, w katalogu źródeł projektu.

### 10.3 Klucze

Klucze można pisać po angielsku albo po polsku; są równoważne.

| Klucz (angielski) | Klucz (polski) | Wartość | Znaczenie |
|---|---|---|---|
| `standard` | `standard` | `"ITA-MD MAJOR.MINOR"` | wersja standardu projektu |
| `stubs` | `zaślepki` | obiekt | brzmienie zaślepek |
| `stubs.block` | `zaślepki.blok` | tekst | zdanie zaślepki bloku |
| `stubs.cell` | `zaślepki.komórka` | tekst | tekst komórki zaślepionego wiersza |
| `levels` | `poziomy` | obiekt | poziomy konfiguracji |
| `levels.fact` | `poziomy.fakt` | nazwa faktu | fakt, z którego `TABELA · kolumny: poziom` czyta poziom konfiguracji |
| `levels.values` | `poziomy.wartości` | lista stałych | poziomy od najniższego do najwyższego |
| `constants` | `stałe` | lista stałych | dozwolone stałe poza poziomami i wartościami faktów wyliczeniowych |

Wartości poziomów i stałe są stałymi w rozumieniu 5.3 (zaczynają się wielką literą). Nazwa faktu poziomu jest nazwą faktu (zaczyna się małą literą).

Ustawienia przykładów tego podręcznika (poziomy i stałe, bez zaślepek, więc zaślepki są domyślne):

```json itamd-ustawienia id=set-levels
{
  "standard": "ITA-MD 1.2",
  "poziomy": {"fakt": "plan", "wartości": ["Basic", "Standard", "Premium"]},
  "stałe": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

Te same ustawienia z własnym brzmieniem zaślepek:

```json itamd-ustawienia id=set-full
{
  "standard": "ITA-MD 1.2",
  "zaślepki": {"blok": "Usługa niedostępna w Twoim planie.", "komórka": "niedostępne"},
  "poziomy": {"fakt": "plan", "wartości": ["Basic", "Standard", "Premium"]},
  "stałe": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

Klucze angielskie znaczą to samo:

```json itamd-ustawienia id=set-full-en
{
  "standard": "ITA-MD 1.2",
  "stubs": {"block": "Usługa niedostępna w Twoim planie.", "cell": "niedostępne"},
  "levels": {"fact": "plan", "values": ["Basic", "Standard", "Premium"]},
  "constants": ["Courier", "Pickup", "Email", "Phone", "Dedicated"]
}
```

### 10.4 Poziomy i stałe

- **Poziomy** porządkują wartości jednego faktu (w przykładach `plan`: `Basic` < `Standard` < `Premium`). Porównania `<`, `<=`, `>`, `>=` są dozwolone tylko między wartościami poziomów (9.2). Fakt typu `poziom`/`level` w słowniku przyjmuje wyłącznie te wartości.
- Bez zdefiniowanych poziomów: porównanie kolejności to IMD-403 (komunikat mówi, że poziomy nie są zdefiniowane w `itamd.json`), dyrektywa `TABELA` to IMD-308, a fakt typu `poziom`/`level` w słowniku to IMD-501.
- **Stałe**: lista `stałe`/`constants` razem z wartościami poziomów i wartościami faktów wyliczeniowych słownika tworzy zbiór znanych stałych. Stała spoza tego zbioru daje ostrzeżenie IMD-404. Gdy nic z tego nie jest znane, ostrzeżenia nie ma.

### 10.5 Bez pliku ustawień

| Ustawienie | Wartość domyślna |
|---|---|
| zaślepka bloku | w języku słowa kluczowego dyrektywy, która zaślepia: `Nie dotyczy.` (polskie) albo `Not applicable.` (angielskie) |
| zaślepka komórki | `nie dotyczy` (polskie) albo `not applicable` (angielskie) |
| poziomy | brak: porównania kolejności i `TABELA` są błędami (10.4) |
| stałe | brak: bez ostrzeżeń IMD-404 |

Ustawione zaślepki zastępują brzmienie domyślne w obu językach (przykład w 4.3).

### 10.6 Nieprawidłowy plik ustawień

Plik, który nie jest poprawnym JSON-em albo ma wartość niewłaściwego rodzaju, daje błąd IMD-507. Kompilator zatrzymuje się (fail closed, rozdział 15), tak jak przy nieprawidłowym słowniku.

```json itamd-ustawienia id=set-bad-json oczekuj=IMD-507
{"zaślepki": {"blok": "Nie dotyczy.",}}
```

```json itamd-ustawienia id=set-bad-type oczekuj=IMD-507
{"poziomy": {"fakt": "plan", "wartości": "Basic, Standard, Premium"}}
```

---

## 11. Słownik faktów i zestaw faktów

### 11.1 Pojęcie

**Fakt** to nazwana wartość opisująca konfigurację (np. `plan`, `express`). Zbiór faktów jest **zamknięty** i należy do **projektu**, który pisze źródła z dyrektywami. Standard nie definiuje żadnego faktu; fakt poziomu wskazuje plik ustawień (10.3).

Dodanie, zmiana albo usunięcie faktu to zmiana **słownika projektu**, nie standardu. Najpierw zmienia się słownik, potem źródła.

### 11.2 Plik słownika

Projekt deklaruje słownik w pliku **`itamd-vocabulary.json`** albo **`itamd-slownik.json`** w katalogu źródeł albo w dowolnym katalogu nadrzędnym. Narzędzia szukają go, idąc od katalogu dokumentu w górę; obowiązuje **pierwszy** znaleziony katalog ze słownikiem. W jednym katalogu POWINIEN leżeć jeden słownik; gdy leżą oba, obowiązuje `itamd-slownik.json`. Słownik:

- deklaruje wersję standardu (`standard`), więc jest też deklaracją wersji projektu (2.3);
- pozwala sprawdzić każdy fakt w źródle (IMD-402) i każdą stałą porównywaną z faktem (IMD-403, IMD-405);
- pozwala sprawdzić zestaw faktów przed kompilacją (IMD-503…505);
- daje przeglądarkom krótkie etykiety, które zastępują identyfikatory w oznaczeniach, oraz opisy w podpowiedziach.

Klucze można pisać po polsku albo po angielsku; są równoważne:

| Klucz (polski) | Klucz (angielski) | Wymagane | Znaczenie |
|---|---|---|---|
| `standard` | `standard` | tak | `"ITA-MD MAJOR.MINOR"`, np. `"ITA-MD 1.2"` |
| `nazwa` | `name` | nie | nazwa słownika w komunikatach |
| `opis` | `description` | nie | opis słownika |
| `fakty` | `facts` | tak | obiekt: nazwa faktu → definicja |
| `fakty.*.typ` | `facts.*.type` | tak | `logiczny`, `poziom`, `wyliczeniowy` = `boolean`, `level`, `enum` |
| `fakty.*.wartości` | `facts.*.values` | dla typu wyliczeniowego | niepusta lista stałych (np. `["Courier", "Pickup"]`); dla innych typów zabronione |
| `fakty.*.etykieta` | `facts.*.label` | nie | krótka nazwa dla czytelnika, np. `"sposób dostawy"` |
| `fakty.*.opis` | `facts.*.description` | nie | co fakt znaczy i skąd bierze się wartość |

| Typ | Wartość w zestawie faktów |
|---|---|
| `logiczny` / `boolean` | `true` albo `false` |
| `poziom` / `level` | jedna z wartości poziomów z ustawień (10.3); jedyny typ z kolejnością |
| `wyliczeniowy` / `enum` | jedna z `wartości` albo `""` (nie ustawiono) |

Nazwa faktu jest identyfikatorem faktu (5.3): zaczyna się małą literą albo `_`, dalej litery łacińskie bez znaków diakrytycznych, cyfry, `_`. Nie może być słowem wyrażenia. Nieznany klucz to błąd IMD-501; wyjątek: klucze ze słownika, który deklaruje nowszą wersję MINOR niż obsługiwana przez narzędzie, są pomijane (zgodność w przód w obrębie wersji głównej).

```json itamd-slownik id=voc-example ustawienia=set-levels
{
  "standard": "ITA-MD 1.2",
  "nazwa": "katalog usług (fragment)",
  "fakty": {
    "plan": {"typ": "poziom", "etykieta": "plan", "opis": "Plan usług: Basic, Standard albo Premium"},
    "express": {"typ": "logiczny", "etykieta": "dostawa ekspresowa"},
    "delivery": {"typ": "wyliczeniowy", "wartości": ["Courier", "Pickup"], "etykieta": "sposób dostawy"}
  }
}
```

Słownik z kluczami angielskimi pokazuje rozdział 21.2.

Błędne słowniki:

```json itamd-slownik id=voc-bad oczekuj=IMD-501
{
  "standard": "ITA-MD 1.2",
  "fakty": {
    "Express": {"typ": "logiczny"},
    "sposób_dostawy": {"typ": "logiczny"},
    "delivery": {"typ": "wyliczeniowy"}
  }
}
```

```json itamd-slownik id=voc-other-version oczekuj=IMD-502
{"standard": "ITA-MD 2.0", "fakty": {}}
```

### 11.3 Zestaw faktów (plik faktów, profil)

**Zestaw faktów** opisuje jedną konfigurację: obiekt JSON z wartościami faktów. Może to być sam obiekt faktów albo obiekt, w którym fakty są w polu `fakty` (lub `facts`). Wartości: `true`/`false` (fakty logiczne), tekst (poziom, wyliczeniowy), `null` (pusty tekst, „nie ustawiono”). Liczby, listy i obiekty to błąd IMD-505. Niepoprawny JSON to IMD-506. W narzędziach md-files zestaw faktów nazywa się też **profilem** („Podgląd dla profilu…”, `--itamd-profile`).

```json itamd-fakty id=f-example
{"plan": "Standard", "express": true, "delivery": "Courier"}
```

```json itamd-fakty id=f-bad-json oczekuj=IMD-506
{"plan": "Standard",}
```

Ze słownikiem kompilator sprawdza zestaw przed oceną: każdy fakt słownika jest obecny (IMD-503), nie ma faktów spoza słownika (IMD-504), każda wartość ma właściwy typ (IMD-505).

```json itamd-fakty id=f-incomplete
{"plan": "Standard", "express": "tak", "color": true}
```

```text itamd-kompilacja zrodlo=block fakty=f-incomplete slownik=voc-example ustawienia=set-levels
IMD-503 (błąd): brak faktu „delivery” w zestawie faktów
IMD-504 (błąd): fakt „color” nie należy do słownika „katalog usług (fragment)”
IMD-505 (błąd): fakt „express” (typ logiczny) ma wartość "tak"; oczekiwano: true albo false
```

### 11.4 Fakt poziomu

Dyrektywa `TABELA · kolumny: poziom` czyta poziom konfiguracji z faktu wskazanego w ustawieniach (`poziomy.fakt`, w przykładach `plan`). Projekt, który używa `TABELA`, MUSI mieć w ustawieniach poziomy z faktem, a w słowniku ten fakt typu `poziom`/`level`.

---

## 12. Kotwice i odnośniki

### 12.1 Kotwica jednostki

**Kotwica** nadaje jednostce (nagłówkowi, punktowi, akapitowi, wierszowi tabeli) stały identyfikator, do którego mogą prowadzić odnośniki. Zapis: `{#id}` **na początku tekstu bloku**, po znacznikach bloku (`##` nagłówka, `1.` punktu, początek akapitu, początek pierwszej komórki wiersza, także po dyrektywie wiersza), z **jedną spacją** po `}`.

- `id`: małe litery łacińskie i cyfry, części oddzielone pojedynczym `-`, zaczyna się literą: `returns`, `free-return`, `item-3a`.
- Ta sama kotwica występuje w źródle tylko raz (IMD-801). Jedyny wyjątek: **wzajemnie wyłączne gałęzie jednego bloku** (`JEŻELI … ALBO JEŻELI … W PRZECIWNYM RAZIE`, także bloki zagnieżdżone w nich) mogą nadać swoim jednostkom tę samą kotwicę, bo egzemplarz zachowuje tylko jedną z gałęzi; dzięki temu odnośniki do jednostki działają w każdej konfiguracji (przykład w 12.3). Dwa osobne bloki nie są wzajemnie wyłączne, nawet gdy ich warunki nigdy nie są prawdziwe jednocześnie.
- Kotwicę stawiasz tylko przy jednostce, do której prowadzi co najmniej jeden odnośnik (reguła autorska; narzędzia jej nie sprawdzają, bo odnośnik może stać w innej części złożonego dokumentu).
- Schemat identyfikatorów to konwencja Twojego projektu, nie część standardu. Przykład: prefiks części i numery jednostki, `terms-5-2` dla pkt 2 sekcji 5 części `terms`; wiersz tabeli według pozycji, `prices-3a`.

### 12.2 Odnośnik wewnętrzny

**Odnośnik** `[tekst](#id)` prowadzi do kotwicy w tym samym dokumencie albo w innej części złożonego dokumentu (części łączy narzędzie Twojego projektu). Odnośnik do jednostki, która może zostać zaślepiona, bramkuje się tym samym warunkiem co jednostkę (reguła autorska 3). **Odnośnik zewnętrzny** to `[tekst](https://…)`, bezwzględny adres źródła oficjalnego. Odnośnik nie stoi w wyrażeniu dyrektywy `⟦…⟧`; może stać w tekście warunkowym.

### 12.3 Kompilacja i wyświetlanie

- Kompilator zostawia kotwice i odnośniki **bez zmian**; egzemplarz ma je w tym samym miejscu.
- **Zaślepka nie ma kotwicy**: przy `zaślepka: numer` albo `zaślepka: tytuł` linia zaślepki zachowuje oznaczenie (i tytuł) bez `{#id}`, bo jednostka usunięta dyrektywą nie jest celem odnośnika. Odnośnik do tej jednostki jest wtedy drukowany jako sam tekst (następny punkt). Przy `zaślepka: brak` jednostka znika razem z kotwicą.
- Przeglądarka i eksport HTML (mdread, md2html) usuwają `{#id} ` z tekstu i nadają elementowi (nagłówkowi, akapitowi, punktowi listy, wierszowi tabeli) `id="id"`. W źródle ITA-MD (dokumencie z co najmniej jedną kotwicą albo dyrektywą) odnośnik `[tekst](#id)` do kotwicy, której nie ma w dokumencie (jednostka zaślepiona, usunięta przez `zaślepka: brak`, jednostka w innej części), jest drukowany jako sam tekst, bez odnośnika i bez błędu: narzędzie, które widzi jeden plik, nie odróżni odnośnika do innej części od martwego odnośnika; martwy odnośnik (cel, którego nie ma w całym złożonym dokumencie) sprawdza narzędzie Twojego projektu, które łączy części. Odnośniki do samego `#` i do identyfikatorów zapisanych w HTML zostają odnośnikami. Pozostałe dokumenty zachowują odnośniki `#sekcja` bez zmian, więc zwykły spis treści dalej działa.
- Eksport do Worda usuwa kotwice; odnośniki wewnętrzne stają się samym tekstem, zewnętrzne zostają (klikalne odnośniki wewnętrzne i zakładki Worda: późniejsza wersja md-files).
- **Tekst bez znaczników** (`plain`): najpierw usunięta każda kotwica `{#id} `, potem każdy odnośnik ITA-MD zamieniony na jego tekst. Odnośnik ITA-MD ma cel `#id` albo `https://…` i tekst bez nawiasów kwadratowych (może zawierać `**…**`); każdy inny odnośnik (np. do pliku) zostaje bez zmian. Narzędzia porównują treść w tej postaci, więc dodanie kotwicy albo odnośnika nie jest zmianą treści (`md_core::itamd::plain`; wzorce są takie jak we wzorcowej implementacji, więc obie dają ten sam tekst bajt w bajt).

```markdown itamd id=anchors oczekuj=ok
## {#returns} 5. Zwroty

1. {#return-period} **Termin.** Zamówienie możesz zwrócić w ciągu 30 dni.

> 🔀 ⟦JEŻELI plan == Premium · zaślepka: brak⟧

2. {#free-return} **Darmowy zwrot.** W planie Premium zwrot jest bezpłatny.
> 🔀 ⟦KONIEC⟧


Termin zwrotu liczy się od dnia doręczenia ([punkt 1](#return-period))⟦JEŻELI plan == Premium⟧; zwrot jest bezpłatny ([punkt 2](#free-return))⟦KONIEC⟧.
```

```markdown itamd-egzemplarz zrodlo=anchors fakty=f-basic
## {#returns} 5. Zwroty

1. {#return-period} **Termin.** Zamówienie możesz zwrócić w ciągu 30 dni.

Termin zwrotu liczy się od dnia doręczenia ([punkt 1](#return-period)).
```

```markdown itamd-egzemplarz zrodlo=anchors fakty=f-premium
## {#returns} 5. Zwroty

1. {#return-period} **Termin.** Zamówienie możesz zwrócić w ciągu 30 dni.

2. {#free-return} **Darmowy zwrot.** W planie Premium zwrot jest bezpłatny.

Termin zwrotu liczy się od dnia doręczenia ([punkt 1](#return-period)); zwrot jest bezpłatny ([punkt 2](#free-return)).
```

Zaślepka nie ma kotwicy. Egzemplarz zachowuje odnośnik w tekście, a przeglądarka drukuje go jako sam tekst, bo jego cel zniknął:

```markdown itamd id=anchor-stub oczekuj=ok
> 🔀 ⟦JEŻELI express · zaślepka: tytuł⟧

4. {#express} **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.
> 🔀 ⟦KONIEC⟧


Zobacz [dostawa ekspresowa](#express).
```

```markdown itamd-egzemplarz zrodlo=anchor-stub fakty=f-standard
4. **Dostawa ekspresowa.** Nie dotyczy.

Zobacz [dostawa ekspresowa](#express).
```

Powtórzona kotwica:

```markdown itamd id=anchor-twice oczekuj=IMD-801
## {#returns} 5. Zwroty

## {#returns} 6. Reklamacje
```

Gałęzie alternatywne jednego bloku mogą mieć tę samą kotwicę: egzemplarz zachowuje jedną z nich, więc odnośnik działa w każdej konfiguracji:

```markdown itamd id=anchor-branches oczekuj=ok
> 🔀 ⟦JEŻELI express⟧

4. {#delivery} **Dostawa ekspresowa.** Tego samego dnia.
> 🔀 ⟦W PRZECIWNYM RAZIE⟧

4. {#delivery} **Dostawa.** W ciągu pięciu dni roboczych.
> 🔀 ⟦KONIEC⟧


Zobacz [dostawa](#delivery).
```

```markdown itamd-egzemplarz zrodlo=anchor-branches fakty=f-standard
4. {#delivery} **Dostawa.** W ciągu pięciu dni roboczych.

Zobacz [dostawa](#delivery).
```

Dwa osobne bloki nie są wzajemnie wyłączne, nawet gdy ich warunki nigdy nie są prawdziwe jednocześnie:

```markdown itamd id=anchor-blocks oczekuj=IMD-801
> 🔀 ⟦JEŻELI express⟧

4. {#delivery} **Dostawa ekspresowa.** Tego samego dnia.
> 🔀 ⟦KONIEC⟧

> 🔀 ⟦JEŻELI plan == Basic⟧

4. {#delivery} **Dostawa.** W ciągu pięciu dni roboczych.
> 🔀 ⟦KONIEC⟧
```

---

## 13. Semantyka kompilacji

### 13.1 Bloki

Dla każdego bloku, od początku dokumentu, kompilator ocenia warunki gałęzi `JEŻELI` i `ALBO JEŻELI` po kolei i bierze **pierwszą prawdziwą**. Gdy żadna nie jest prawdziwa, bierze gałąź `W PRZECIWNYM RAZIE`. Gdy jej nie ma, wstawia **zaślepkę** (13.2). Bloki zagnieżdżone w wybranej gałęzi kompiluje się tak samo; gałęzi niewybranych się nie ocenia.

Linia każdej dyrektywy blokowej znika **razem z jedną pustą linią po niej** (4.8).

### 13.2 Zaślepki

Brzmienie zaślepek:

| Gdzie | Z ustawieniami | Bez ustawień, dyrektywa polska | Bez ustawień, dyrektywa angielska |
|---|---|---|---|
| blok (akapit) | `zaślepki.blok` / `stubs.block` | `Nie dotyczy.` | `Not applicable.` |
| komórka tabeli | `zaślepki.komórka` / `stubs.cell` | `nie dotyczy` | `not applicable` |

Język decyduje dyrektywa, która zaślepia: dla bloku jego `JEŻELI`/`IF`, dla wiersza jego `WIERSZ`/`ROW`.

Treść zaślepki bloku zależy od **pierwszej linii bloku**: pierwszej niepustej linii pierwszej gałęzi (jeżeli gałąź zaczyna się od bloku zagnieżdżonego, to pierwszej linii jego pierwszej gałęzi), po usunięciu dyrektyw. Kompilator rozpoznaje w niej **oznaczenie jednostki**:

- **nagłówek** `#`…`######`, a w jego tekście oznaczenie: opcjonalnie `§` (ze spacją albo bez), opcjonalna wielka litera, cyfry, opcjonalna mała litera, opcjonalnie `.cyfry`, opcjonalna kropka, potem spacja albo koniec. Przykłady: `A4.`, `§ 1a.`, `4.`, `5.1`, `B16.3.`;
- **punkt**: wcięcie, potem `6.`, `1a.`, `a.` albo `1)`, potem spacja.

| `zaślepka:` | pierwsza linia | wynik |
|---|---|---|
| `numer` (domyślna) | `## A4. Dostawa ekspresowa` | `## A4.`, pusta linia, zdanie zaślepki |
| `numer` | `6. **Tytuł.** treść…` | `6. ` i zdanie zaślepki |
| `tytuł` | `### 2a. Raport miesięczny` | cały nagłówek, pusta linia, zdanie zaślepki |
| `tytuł` | `6. **Tytuł.** treść…` | `6. **Tytuł.** ` i zdanie zaślepki (pogrubiona etykieta z początku punktu) |
| `brak` | dowolna | nic |

Nagłówek bez oznaczenia (np. `## Tabela zbiorcza`) zostaje w całości także przy `numer`. Blok z zaślepką `numer` albo `tytuł`, którego pierwsza linia nie jest nagłówkiem ani punktem, to błąd IMD-602.

```markdown itamd id=stubs oczekuj=ok ustawienia=set-levels
> 🔀 ⟦JEŻELI express⟧

## A4. Dostawa ekspresowa

Paczki zamówione do południa wysyłamy tego samego dnia.
> 🔀 ⟦KONIEC⟧


> 🔀 ⟦JEŻELI plan >= Standard · zaślepka: tytuł⟧

### 2a. Raport miesięczny

1. Raport obejmuje wszystkie zamówienia z miesiąca.
> 🔀 ⟦KONIEC⟧


> 🔀 ⟦JEŻELI gift_wrap · zaślepka: tytuł⟧

7. **Pakowanie na prezent.** Zamówienie pakujemy w papier ozdobny.
> 🔀 ⟦KONIEC⟧


> 🔀 ⟦JEŻELI gift_wrap · zaślepka: brak⟧

Pakowanie rozliczamy według poz. 5.1 cennika.
> 🔀 ⟦KONIEC⟧
```

```json itamd-fakty id=f-stubs
{"express": false, "plan": "Basic", "gift_wrap": false}
```

Bez zaślepek w ustawieniach (brzmienie domyślne, dyrektywy polskie):

```markdown itamd-egzemplarz zrodlo=stubs fakty=f-stubs ustawienia=set-levels
## A4.

Nie dotyczy.

### 2a. Raport miesięczny

Nie dotyczy.

7. **Pakowanie na prezent.** Nie dotyczy.
```

Z zaślepkami z ustawień:

```markdown itamd-egzemplarz zrodlo=stubs fakty=f-stubs ustawienia=set-full
## A4.

Usługa niedostępna w Twoim planie.

### 2a. Raport miesięczny

Usługa niedostępna w Twoim planie.

7. **Pakowanie na prezent.** Usługa niedostępna w Twoim planie.
```

**Jedna jednostka na blok z zaślepką.** Gałąź bloku z zaślepką `numer` albo `tytuł`, który nie zaczyna się od nagłówka, może zawierać tylko jedną linię będącą nagłówkiem albo punktem na poziomie bloku (punkty głębiej wcięte się nie liczą). Inaczej zaślepka zastąpiłaby kilka jednostek jednym oznaczeniem i numeracja by zniknęła (IMD-601).

```markdown itamd id=two-units oczekuj=IMD-601
> 🔀 ⟦JEŻELI gift_wrap⟧

6. **Pakowanie na prezent.** Zamówienie pakujemy w papier ozdobny.
7. **Bilecik.** Do paczki dołączamy bilecik z życzeniami.
> 🔀 ⟦KONIEC⟧
```

### 13.3 Wiersze

- Warunek prawdziwy: wiersz zostaje; dyrektywa znika razem z białymi znakami po niej, a ciąg `|  ` (kreska i dwie spacje) zamienia się na `| `.
- Warunek fałszywy, bez opcji albo `zaślepka: brak`: wiersz znika.
- `zaślepka: numer`: zostaje pierwsza komórka; w drugiej jest zaślepka komórki; pozostałe komórki są puste.
- `zaślepka: tytuł`: zostają dwie pierwsze komórki (gdy tabela ma ich więcej niż dwie); w trzeciej jest zaślepka komórki; pozostałe są puste.

Przykład w 6.3.

### 13.4 Tabele poziomów

Dla tabeli pod `⟦TABELA · kolumny: poziom⟧` kompilator:

1. usuwa linię dyrektywy i wszystkie puste linie między nią a tabelą;
2. zostawia kolumny: pierwszą (zawsze), każdą, której nagłówek nie zawiera wartości poziomu, oraz kolumnę poziomu równego faktowi poziomu z ustawień;
3. usuwa wiersze danych, w których komórka poziomu konfiguracji jest pusta: `—`, `–` albo `-`, ewentualnie z dopiskiem w nawiasie, np. `— (brak)`;
4. zapisuje tabelę w postaci `| a | b |`.

Przykład w 6.4.

### 13.5 Dyrektywy w linii

Kompilator czyta linię od lewej, ze stosem otwartych warunków. Tekst trafia do wyniku tylko wtedy, gdy **wszystkie** otwarte warunki nad nim są prawdziwe w swoich bieżących gałęziach. `ALBO JEŻELI` jest oceniane tylko wtedy, gdy żadna wcześniejsza gałąź grupy nie została wybrana. Tekst między dyrektywami przechodzi **dokładnie** (ze spacjami), dlatego autor umieszcza spacje i znaki interpunkcyjne wewnątrz gałęzi tak, żeby każda wersja zdania była poprawna (reguła autorska 2).

### 13.6 Porządkowanie

Po przebiegach kompilator porządkuje tekst (poza blokami kodu):

1. linia `---`, oddzielona od poprzedniej linii `---` wyłącznie pustymi liniami (co najmniej jedną), znika razem z tymi pustymi liniami; usunięte sekcje nie zostawiają więc stosu linii poziomych;
2. ciągi pustych linii zamieniają się na jedną pustą linię;
3. białe znaki na początku i końcu tekstu oraz końcowe linie `---` znikają;
4. tekst kończy się dokładnie jednym znakiem nowej linii.

### 13.7 Gwarancja układu

Ponieważ linia dyrektywy znika razem z jedną pustą linią, a porządkowanie scala ciągi pustych linii, egzemplarz ma taki układ, jaki miałoby źródło napisane od razu dla tej konfiguracji. Migracja z innego zapisu warunków (20.3) może to wykorzystać: egzemplarze przed migracją i po niej powinny być bajtowo identyczne.

---

## 14. Kolejność przebiegów i jej konsekwencje

Kompilator wykonuje przebiegi **w tej kolejności**:

1. **bloki** (13.1, 13.2);
2. **wiersze** (13.3);
3. **tabele poziomów** (13.4);
4. **dyrektywy w linii** (13.5);
5. **porządkowanie** (13.6).

Konsekwencje:

- Wiersz, dyrektywa w linii albo tabela wewnątrz fałszywego bloku znika z blokiem i **nie jest oceniana**. Fakt użyty tylko tam nie musi mieć wartości (o ile kompilator nie sprawdza zestawu ze słownikiem, który i tak wymaga wszystkich faktów).
- Warunek wiersza jest oceniany przed dyrektywami w linii tego wiersza. Gdy wiersz znika, jego dyrektywy w linii nie są oceniane.
- Tabela poziomów jest przycinana przed przebiegiem w linii, więc dyrektywy w linii w usuniętych kolumnach nie są oceniane.
- Zaślepki powstają w pierwszym przebiegu i nie zawierają dyrektyw.
- Porządkowanie działa na tekście po wszystkich przebiegach, więc usunięcie kilku sąsiednich sekcji nie zostawia pustych miejsc.

```markdown itamd id=order oczekuj=ok
> 🔀 ⟦JEŻELI express⟧

## 4. Dostawa ekspresowa: cennik

| Strefa | Opłata |
|---|---|
| ⟦WIERSZ insurance⟧Miasto z ubezpieczeniem | 7 € |
> 🔀 ⟦KONIEC⟧


Koniec cennika.
```

```json itamd-fakty id=f-no-express
{"express": false}
```

Fakt `insurance` nie jest potrzebny, bo blok jest fałszywy i jego wiersz nie jest oceniany:

```markdown itamd-egzemplarz zrodlo=order fakty=f-no-express
## 4.

Nie dotyczy.

Koniec cennika.
```

```json itamd-fakty id=f-express
{"express": true}
```

Przy prawdziwym bloku wiersz jest oceniany i brak faktu zatrzymuje kompilację:

```text itamd-kompilacja zrodlo=order fakty=f-express
linia 7: IMD-503 (błąd): wyrażenie „insurance” czyta fakt „insurance”, którego nie ma w zestawie faktów
```

---

## 15. Zachowanie kompilatora: fail closed

Kompilator zatrzymuje się na pierwszym etapie, który znajdzie błąd, i **nie wytwarza żadnego egzemplarza**:

1. **Sprawdzenie ustawień i słownika.** Nieprawidłowy plik ustawień (IMD-507) albo słownika (IMD-501, IMD-502) zatrzymuje kompilację.
2. **Sprawdzenie źródła.** Pełne sprawdzenie (rozdziały 4–9, 12, 13.2). Każdy błąd (nie ostrzeżenie) zatrzymuje kompilację.
3. **Sprawdzenie zestawu faktów** ze słownikiem, jeżeli słownik jest dostępny: IMD-503, IMD-504, IMD-505.
4. **Ocena.** Brak faktu (IMD-503) albo porównanie kolejności wartości, które nie są wartościami poziomów (IMD-604), zatrzymuje kompilację.
5. **Kontrola wyniku.** Jeżeli w egzemplarzu (poza kodem) został nawias `⟦`/`⟧` albo linia `> 🔀`, kompilator odrzuca wynik (IMD-603). W poprawnej implementacji to się nie zdarza; kontrola chroni przed błędem samego kompilatora.

Ostrzeżenia (IMD-005, IMD-106, IMD-307, IMD-404) nie zatrzymują kompilacji, ale kompilator je zgłasza.

Kompilator zgłasza **wszystkie** znalezione błędy danego etapu, z kodem i numerem linii źródła. Wynik jest deterministyczny i ma końce linii LF.

```markdown itamd id=comparison oczekuj=ok ustawienia=set-levels
Dostawa⟦JEŻELI delivery > plan⟧ priorytetowa⟦KONIEC⟧.
```

```json itamd-fakty id=f-comparison
{"delivery": "Courier", "plan": "Premium"}
```

```text itamd-kompilacja zrodlo=comparison fakty=f-comparison ustawienia=set-levels
linia 1: IMD-604 (błąd): wyrażenie „delivery > plan” porównuje kolejność wartości „Courier” i „Premium”; kolejność jest określona tylko między poziomami: Basic, Standard, Premium
```

```text itamd-kompilacja zrodlo=block-no-end fakty=f-standard
linia 1: IMD-101 (błąd): ⟦JEŻELI⟧ bez ⟦KONIEC⟧: blok nie jest zamknięty do końca pliku
```

**Przetwarzanie właściwe projektowi.** Kompilator MOŻE być częścią generatora projektu, który przed kompilacją wycina fragment dokumentu (np. część bez nagłówka i historii zmian) i po niej wykonuje własne kroki (np. usunięcie podpowiedzi dla redaktora). Takie kroki są poza standardem i NIE MOGĄ zmieniać znaczenia dyrektyw. Biblioteka `md-core` udostępnia przebiegi bez porządkowania (`itamd::project`) i porządkowanie osobno (`itamd::cleanup`), żeby projekt mógł wstawić swoje kroki między nimi; całość to `itamd::compile`.

---

## 16. Katalog błędów

Kody mają postać `IMD-nnn`; setka oznacza kategorię. **Waga**: *błąd* czyni źródło niezgodnym i zatrzymuje kompilator; *ostrzeżenie* wskazuje niekanoniczny zapis albo prawdopodobną pomyłkę. Narzędzia piszą komunikaty w języku interfejsu (po polsku: `linia 12: IMD-101 (błąd): …`, po angielsku: `line 12: IMD-101 (error): …`).

| Kod | Waga | Opis | Przykład | Jak naprawić |
|---|---|---|---|---|
| IMD-001 | błąd | Niezamknięta dyrektywa: brak nawiasu zamykającego w tej samej linii | 6.5 | domknij nawias w tej samej linii |
| IMD-002 | błąd | Nieznane słowo kluczowe po nawiasie otwierającym | 4.3, 6.5 | wielkie litery; polskie słowa z polskimi znakami: `JEŻELI`, albo angielskie: `IF` |
| IMD-003 | błąd | Samotny nawias zamykający | 6.5 | usuń nawias albo umieść go we fragmencie kodu |
| IMD-004 | błąd | Nieprawidłowa linia dyrektywy blokowej | 4.7 | `> 🔀 ⟦…⟧`: jedna spacja, emoji bez U+FE0F, nic po dyrektywie |
| IMD-005 | ostrzeżenie | Niekanoniczny zapis dyrektywy | 4.6 | przepisz na postać podaną w komunikacie |
| IMD-006 | błąd | Nieznana opcja | 6.5 | opcje: `zaślepka`/`stub`, `kolumny`/`columns` |
| IMD-007 | błąd | Nieznana wartość opcji | 6.5 | `numer`, `tytuł`, `brak` / `number`, `title`, `none`; `poziom` / `level` |
| IMD-008 | błąd | Opcja niedozwolona w tym miejscu | 6.2, 6.5 | zaślepka tylko przy blokowym `JEŻELI`/`IF` i `WIERSZ`/`ROW` |
| IMD-009 | błąd | Powtórzona opcja | 6.5 | zostaw jedną |
| IMD-010 | błąd | Brak wyrażenia | 6.3, 6.5 | dopisz warunek |
| IMD-011 | błąd | Zbędne wyrażenie | 6.5 | `W PRZECIWNYM RAZIE`, `KONIEC`, `TABELA` (i angielskie odpowiedniki) bez wyrażenia |
| IMD-101 | błąd | JEŻELI bez KONIEC (blok) | 6.1 | dopisz `> 🔀 ⟦KONIEC⟧` |
| IMD-102 | błąd | KONIEC bez JEŻELI (blok) | 6.1 | usuń albo dopisz początek bloku |
| IMD-103 | błąd | ALBO JEŻELI albo W PRZECIWNYM RAZIE poza blokiem | 6.1 | gałąź należy do bloku `JEŻELI` |
| IMD-104 | błąd | Gałąź po W PRZECIWNYM RAZIE (blok) | 6.1 | `W PRZECIWNYM RAZIE` jest ostatnia |
| IMD-105 | błąd | Brak pustej linii po dyrektywie blokowej | 4.8 | wstaw pustą linię |
| IMD-106 | ostrzeżenie | Różne wcięcie linii jednego bloku | 6.1 | to samo wcięcie dla `JEŻELI`, gałęzi i `KONIEC` |
| IMD-201 | błąd | JEŻELI w linii bez KONIEC w tej samej linii | 6.2 | zamknij w tej samej linii albo użyj bloku |
| IMD-202 | błąd | KONIEC w linii bez JEŻELI | 6.2 | usuń albo dopisz `⟦JEŻELI …⟧` przed nim |
| IMD-203 | błąd | ALBO JEŻELI albo W PRZECIWNYM RAZIE w linii bez JEŻELI | 6.2 | gałąź stoi po `⟦JEŻELI …⟧` w tej samej linii |
| IMD-204 | błąd | Gałąź po W PRZECIWNYM RAZIE (w linii) | 6.2 | `W PRZECIWNYM RAZIE` jest ostatnia |
| IMD-205 | błąd | Dyrektywa w linii przekracza granicę komórki tabeli | 6.2 | cała grupa w jednej komórce |
| IMD-301 | błąd | WIERSZ poza początkiem pierwszej komórki wiersza tabeli | 6.3 | `\| ⟦WIERSZ …⟧treść \| …` |
| IMD-302 | błąd | Więcej niż jedna dyrektywa WIERSZ w wierszu | 6.3 | połącz warunki: `a and b` |
| IMD-303 | błąd | TABELA poza linią blokową | 6.4 | `> 🔀 ⟦TABELA · kolumny: poziom⟧` w osobnej linii |
| IMD-304 | błąd | Po dyrektywie TABELA nie następuje tabela | 6.4 | dyrektywa stoi tuż przed tabelą |
| IMD-305 | błąd | TABELA bez opcji „kolumny: poziom” | 6.4 | dopisz opcję |
| IMD-306 | błąd | WIERSZ w linii blokowej | 6.3 | przenieś do pierwszej komórki wiersza |
| IMD-307 | ostrzeżenie | Tabela pod dyrektywą TABELA nie ma kolumn Poziomów | 6.4 | nagłówek nazywa poziomy albo usuń dyrektywę |
| IMD-308 | błąd | TABELA bez zdefiniowanych poziomów | 6.4 | zdefiniuj poziomy w `itamd.json` (10.3) |
| IMD-401 | błąd | Błąd składni wyrażenia | 9.3 | gramatyka 5.3 |
| IMD-402 | błąd | Identyfikator spoza słownika faktów | 9.3 | popraw nazwę albo dodaj fakt do słownika |
| IMD-403 | błąd | Porównanie kolejności poza Poziomami | 9.3 | `in [Standard, Premium]` zamiast porównania wartości, które nie są poziomami; zdefiniuj poziomy w `itamd.json` |
| IMD-404 | ostrzeżenie | Identyfikator przypomina stałą spoza zakresu | 9.3 | popraw literówkę albo dopisz stałą do `stałe`/`constants` |
| IMD-405 | błąd | Wartość spoza dziedziny faktu | 9.3 | porównuj ze stałymi z `wartości` faktu |
| IMD-501 | błąd | Nieprawidłowy plik słownika faktów | 11.2 | popraw JSON i pola |
| IMD-502 | błąd | Słownik dla innej wersji głównej standardu | 11.2 | narzędzie dla tej wersji albo migracja |
| IMD-503 | błąd | Brak faktu w zestawie faktów | 11.3, 14 | uzupełnij zestaw faktów |
| IMD-504 | błąd | Fakt spoza słownika w zestawie faktów | 11.3 | usuń fakt albo dodaj go do słownika |
| IMD-505 | błąd | Wartość faktu niezgodna z typem | 11.3 | wartość według typu (11.2) |
| IMD-506 | błąd | Nieprawidłowy plik faktów | 11.3 | popraw JSON |
| IMD-507 | błąd | Nieprawidłowy plik ustawień | 10.6 | popraw JSON i pola (10.3) |
| IMD-601 | błąd | Blok z zaślepką obejmuje więcej niż jedną jednostkę | 13.2 | podziel na bloki po jednej jednostce |
| IMD-602 | błąd | Blok z zaślepką bez oznaczenia jednostki | 8, 13.2 | `zaślepka: brak` albo zacznij blok od jednostki |
| IMD-603 | błąd | Pozostałość dyrektywy po kompilacji | 15 | błąd kompilatora: zgłoś go |
| IMD-604 | błąd | Porównanie kolejności wartości niebędących Poziomami | 15 | porównuj kolejność tylko wartości poziomów |
| IMD-701 | błąd | Pozostałość znacznika prowizorycznego w komentarzu HTML | 20.3 | przepisz `<!-- @if … -->` na dyrektywę ITA-MD |
| IMD-801 | błąd | Powtórzona kotwica | 12.1 | nadaj jednostkom różne kotwice |

Komunikat każdej diagnostyki zawiera numer linii źródła (dla błędów pliku: nazwę pliku) i opis konkretnego przypadku, np. `linia 12: IMD-101 (błąd): ⟦JEŻELI⟧ bez ⟦KONIEC⟧: blok nie jest zamknięty do końca pliku`.

---

## 17. Reguły autorskie

1. **Jedna jednostka redakcyjna na blok z zaślepką.** Ustęp, punkt albo pozycja: każda w osobnym bloku (IMD-601). Inaczej zaślepka zabierze numerację kilku jednostek.
2. **Każda gałąź dyrektywy w linii zostawia poprawne zdanie.** Spacje i przecinki stoją **wewnątrz** gałęzi:

   ```markdown itamd id=rule-sentence oczekuj=ok
   Zwrot przyjmujemy na zasadach regulaminu⟦JEŻELI plan == Premium⟧, bez opłat⟦KONIEC⟧.
   ```

   W obu egzemplarzach zdanie jest poprawne: „…na zasadach regulaminu.” i „…na zasadach regulaminu, bez opłat.”. Zapis `regulaminu ⟦JEŻELI plan == Premium⟧bez opłat⟦KONIEC⟧.` zostawiłby spację przed kropką.
3. **Nigdy nie odsyłaj do jednostki, która może być zaślepiona, bez bramkowania odesłania.** Jeżeli pozycja 5.2 cennika istnieje tylko przy fakcie `insurance`, odesłanie do niej też stoi pod `insurance` (tak samo odnośnik `[…](#id)`, rozdział 12):

   ```markdown itamd id=rule-reference oczekuj=ok
   g. paczkę wysyłamy kurierem⟦JEŻELI insurance⟧ z ubezpieczeniem (cennik poz. 5.2)⟦KONIEC⟧.
   ```

4. **Bramkuj tylko faktem konfiguracji.** Nigdy kwotą, datą ani wartością, która może się zmienić w czasie obowiązywania dokumentu.
5. **Zapisy, które obowiązują w każdej konfiguracji, nie mają dyrektyw** (np. dane kontaktowe, postanowienia ogólne).
6. **Po `⟦KONIEC⟧` bezpośrednio pod treścią pisz dwie puste linie**, jeżeli po bloku ma zostać pusta linia (4.8).
7. **Wybór zaślepki.** Jednostka numerowana: `numer` (domyślna), żeby numeracja egzemplarza była stała. Jednostka, którą klient może dokupić: `tytuł`, żeby było widać, czego dotyczy. Fragment nienumerowany: `brak`.
8. **Dyrektywy są metadaną.** Zmiana dyrektywy nie zmienia brzmienia tekstu; zmiana brzmienia to zmiana treści dokumentu. Narzędzia projektu mogą liczyć odcisk treści bez dyrektyw (i bez kotwic, 12.3).
9. **Słownik i ustawienia najpierw.** Nowy fakt dopisujesz do słownika, a nowy poziom albo stałą do ustawień, zanim pojawią się w źródle.
10. **Postać kanoniczna.** Pisz dyrektywy w postaci kanonicznej (4.6), żeby różnice między wersjami dokumentów były wyłącznie różnicami treści i warunków.
11. **🔀 tylko dla dyrektyw.** Notatki robocze mają inne emoji (📝, 📋, 🟢…).
12. **Warunek w osobnej linii przed nagłówkiem**, nie w nagłówku: `> 🔀 ⟦JEŻELI …⟧` nad `## A3.`, a nie `## A3.⟦JEŻELI …⟧`. Wtedy zaślepka zachowa oznaczenie.
13. **Jeden język słów kluczowych w dokumencie.** Oba języki są równoważne, ale jeden język czyta się łatwiej, a zaślepki domyślne mają jedno brzmienie.
14. **Kotwice są stałe.** Raz nadanej kotwicy nie zmieniasz, bo prowadzą do niej odnośniki także z innych dokumentów.

---

## 18. Czytanie źródeł w mdread

mdread pokazuje źródło z dyrektywami ITA-MD jako **dokument z oznaczonymi warunkami**. Wszystkie gałęzie są widoczne; nic nie jest ukryte ani oceniane. Napisy interfejsu są w języku systemu (po polsku w polskim systemie, w każdym innym po angielsku; `MDFILES_LANG=pl|en` wymusza język); poniżej nazwy polskie.

![Przykład katalogu usług w mdread: warunki widoczne](images/mdread-source.png)

**Pasek u góry strony** (przyklejony podczas przewijania):

- `ITA-MD 1.2`: dokument jest źródłem z dyrektywami;
- **Warunki: pokaż / ukryj**: włącza i wyłącza oznaczenia. Po ukryciu widać sam tekst wszystkich gałęzi, bez ramek i znaczników. mdread pamięta wybór między uruchomieniami;
- liczniki: bloki, dyrektywy w linii, wiersze, tabele;
- `słownik: …`: nazwa słownika faktów, z którego pochodzą etykiety (podpowiedź pokazuje ścieżkę pliku);
- `błędy: N`, `ostrzeżenia: N`: przejście do listy diagnostyk;
- **Podgląd dla profilu…**: wybór pliku faktów (JSON) i pokazanie egzemplarza skompilowanego dla tej konfiguracji.

**Oznaczenia:**

| Element źródła | Wygląd |
|---|---|
| gałąź `JEŻELI` bloku | ramka z niebieskim paskiem po lewej i znacznikiem „**JEŻELI** plan ≥ Standard” |
| gałąź `ALBO JEŻELI` | ramka z fioletowym paskiem |
| gałąź `W PRZECIWNYM RAZIE` | ramka z bursztynowym paskiem |
| zaślepka bloku | plakietka „zaślepka: numer”; kursywa „(domyślna)”, gdy opcji nie podano |
| dyrektywa w linii | mały znacznik przed fragmentem, fragment podświetlony kolorem gałęzi, znak `⟧` na końcu |
| dyrektywa wiersza | zielony znacznik „**WIERSZ** …” w pierwszej komórce i zielone tło wiersza |
| dyrektywa tabeli | znacznik „**TABELA** kolumny: poziom” nad tabelą |
| błąd w dyrektywie | czerwony znacznik z tekstem źródła; podpowiedź podaje kod i opis |

Znaczniki pokazują słowa kluczowe w języku interfejsu, niezależnie od języka źródła: dyrektywa `⟦IF express⟧` ma w polskim interfejsie znacznik „**JEŻELI** dostawa ekspresowa”. Operatory są przetłumaczone: `and` → „i”, `or` → „lub”, `not` → „nie”, `>=` → „≥”, `<=` → „≤”, `==` → „=”, `!=` → „≠”, `in` → „w”, a fakty mają etykiety ze słownika (bez słownika: identyfikatory). Podpowiedź znacznika pokazuje dyrektywę w źródłowej postaci, numer linii i opisy faktów ze słownika.

**Lista diagnostyk** nad dokumentem wymienia każdy problem z kodem z katalogu i numerem linii.

**Warunki: ukryj** daje widok tekstu bez oznaczeń, przydatny do czytania ciągłego:

![Ten sam dokument z ukrytymi warunkami](images/mdread-hidden.png)

**Podgląd dla profilu…** kompiluje źródło dla wybranego pliku faktów (rozdział 11.3), z ustawieniami i słownikiem znalezionymi od katalogu dokumentu w górę, i pokazuje egzemplarz. Zaślepki są wyszarzone, a pasek podaje plik faktów, liczbę zaślepek oraz przyciski **Pokaż źródło** i **Zmień profil…**. Wybrany profil obowiązuje dla kolejnych otwieranych dokumentów do czasu powrotu do źródła, więc możesz przeglądać cały komplet dokumentów dla jednej konfiguracji. Gdy kompilacja się nie udaje, pasek mówi „podgląd niemożliwy”, a lista diagnostyk podaje przyczynę. Podgląd można też otworzyć od razu: `mdread --itamd-profile facts.json dokument.md`.

![Podgląd egzemplarza dla planu Premium](images/mdread-preview.png)

Kotwice `{#id} ` nie są widoczne w tekście; odnośniki do nich działają, a odnośnik do kotwicy, której nie ma (np. w podglądzie z zaślepioną jednostką), jest zwykłym tekstem (12.3).

Oznaczenia mają odmiany jasną i ciemną (zgodnie z motywem mdread) i kontrast czytelny według WCAG AA. Nie korzystają z żadnych zasobów zewnętrznych. Odświeżanie na żywo działa jak dla każdego dokumentu: po zapisaniu źródła widok aktualizuje się sam.

---

## 19. md2html i md2docx

| Narzędzie i opcje | Co robi z dyrektywami | Ostrzeżenie |
|---|---|---|
| `md2html plik.md` | pokazuje źródło z oznaczeniami, tak jak mdread (eksport HTML widoku źródła) | — |
| `md2html --strip-notes plik.md` | usuwa notatki i dyrektywy, zostawia tekst wszystkich gałęzi | tak |
| `md2html --itamd-profile fakty.json plik.md` | kompiluje; zaślepki wyszarzone | — |
| `md2docx plik.md` | usuwa notatki i dyrektywy, zostawia tekst wszystkich gałęzi | tak |
| `md2docx --keep-notes plik.md` | przekazuje źródło bez zmian (dyrektywy zostają jako tekst) | tak |
| `md2docx --final plik.md` | **odmawia**, gdy źródło ma nieskompilowane dyrektywy | tak |
| `md2docx --itamd-profile fakty.json plik.md` | kompiluje, potem usuwa notatki | — |

Ostrzeżenie (w języku interfejsu) mówi, że plik zawiera dyrektywy ITA-MD 1.2, więc jest źródłem, a nie egzemplarzem (3.2).

Wszystkie narzędzia szukają ustawień `itamd.json` i słownika (`itamd-vocabulary.json` albo `itamd-slownik.json`) od katalogu dokumentu w górę. Z opcją `--itamd-profile` każdy błąd ITA-MD (ustawień, źródła, słownika, zestawu faktów, oceny) zatrzymuje konwersję i nic nie jest zapisywane. Kotwice i odnośniki: rozdział 12.3.

---

## 20. Migracja

### 20.1 Z ITA-MD 1.0 i 1.1 do 1.2

Polskie słowa kluczowe działają bez zmian, a słowniki i ustawienia z `"ITA-MD 1.0"` i `"ITA-MD 1.1"` są przyjmowane. W 1.2 z kodu narzędzi zniknęło jednak wszystko, co zależało od dziedziny, więc projekt deklaruje to w pliku ustawień:

| Co | ITA-MD 1.0 i 1.1 | ITA-MD 1.2 | Co zrobić |
|---|---|---|---|
| Stałe | stała lista wbudowana w standard | każdy identyfikator od wielkiej litery | nic; dla ostrzeżeń IMD-404 wymień stałe w `stałe`/`constants` |
| Poziomy i ich kolejność | wbudowane, z wbudowanym faktem poziomu | z pliku ustawień | wpisz poziomy (od najniższego) i fakt poziomu do `poziomy`/`levels` |
| Brzmienie zaślepek | jedno zdanie wbudowane w standard | domyślne `Nie dotyczy.` / `nie dotyczy` albo z ustawień | jeżeli Twoje dokumenty mają inne zdanie, wpisz je do `zaślepki`/`stubs` |
| Nazwy faktów | dowolny identyfikator, który nie był stałą | identyfikator od małej litery albo `_` | fakt o nazwie od wielkiej litery przemianuj w słowniku, źródłach i zestawach faktów |

Sprawdzenie: skompiluj każde źródło dla tych samych zestawów faktów przed zmianą i po niej; egzemplarze powinny być bajtowo identyczne.

### 20.2 Słowa kluczowe po angielsku

Źródło przenosi się na angielskie słowa kluczowe, zamieniając słowa i opcje według tabeli z 4.3 i 4.5. Wyrażenia się nie zmieniają. Bez zaślepek w ustawieniach zmienia się brzmienie zaślepek domyślnych (na `Not applicable.` / `not applicable`); z zaślepkami w ustawieniach egzemplarze są bajtowo identyczne.

### 20.3 Ze znaczników w komentarzach HTML

Przed ITA-MD 1.0 przez krótki czas używano znaczników w komentarzach HTML. Wycofano je, bo źródłem ma być Markdown bez HTML, a komentarze są niewidoczne w każdej przeglądarce. Odpowiedniki:

| Znacznik w komentarzu HTML | ITA-MD 1.2 (polskie / angielskie) |
|---|---|
| `<!-- @if WYRAŻENIE -->` (w osobnej linii) | `> 🔀 ⟦JEŻELI WYRAŻENIE⟧` / `> 🔀 ⟦IF WYRAŻENIE⟧` + pusta linia |
| `<!-- @if WYRAŻENIE \| stub=number -->` | `· zaślepka: numer` / `· stub: number` |
| `… \| stub=title` / `… \| stub=none` | `· zaślepka: tytuł` / `· zaślepka: brak` (`· stub: title` / `· stub: none`) |
| `<!-- @elif WYRAŻENIE -->` | `> 🔀 ⟦ALBO JEŻELI WYRAŻENIE⟧` / `> 🔀 ⟦ELSE IF WYRAŻENIE⟧` + pusta linia |
| `<!-- @else -->` | `> 🔀 ⟦W PRZECIWNYM RAZIE⟧` / `> 🔀 ⟦ELSE⟧` + pusta linia |
| `<!-- @end -->` | `> 🔀 ⟦KONIEC⟧` / `> 🔀 ⟦END⟧` + pusta linia |
| `<!-- @table … -->` | `> 🔀 ⟦TABELA · kolumny: poziom⟧` / `> 🔀 ⟦TABLE · columns: level⟧` + pusta linia |
| `<!-- @if X -->` … `<!-- @end -->` wewnątrz linii | `⟦JEŻELI X⟧` … `⟦KONIEC⟧` / `⟦IF X⟧` … `⟦END⟧` |
| `<!-- @row WYRAŻENIE -->` | `⟦WIERSZ WYRAŻENIE⟧` / `⟦ROW WYRAŻENIE⟧` na początku pierwszej komórki |

Procedura:

1. Każdy znacznik blokowy zamienia się na linię dyrektywy i **wstawia się po niej jedną pustą linię**. Usunięcie „linii dyrektywy z jedną pustą linią” odtwarza wtedy dokładnie pierwotny układ.
2. Znaczniki w linii i wiersza zamienia się w miejscu.
3. Weryfikacja: egzemplarze wygenerowane przed migracją i po niej muszą być bajtowo identyczne.
4. Kontrola pozostałości: każdy komentarz `<!-- @if|elif|else|end|row|table … -->` w źródle to błąd IMD-701.

```markdown itamd id=leftover oczekuj=IMD-701
<!-- @if express -->

6. **Dostawa ekspresowa.** Wysyłka w dniu zamówienia.
```

---

## 21. Przykład: katalog usług

Krótki katalog usług z trzema planami, dodatkami i sposobem dostawy. Pliki przykładu leżą w katalogu [examples/](examples/): ustawienia `itamd.json`, słownik `itamd-vocabulary.json` (klucze angielskie), źródło z polskimi słowami kluczowymi `katalog.md`, to samo źródło z angielskimi `catalogue.md` oraz zestawy faktów `facts-basic.json` i `facts-premium.json`. Treść dokumentu jest po angielsku, bo oba źródła mają dawać ten sam egzemplarz; różnią się tylko słowami kluczowymi. Możesz je otworzyć w mdread i skompilować md2html albo md2docx.

### 21.1 Źródło

```markdown itamd id=katalog oczekuj=ok slownik=voc-catalogue ustawienia=set-catalogue plik=examples/katalog.md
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

Co mówią dyrektywy:

- **Sekcja 1**: tabela cen pokazuje tylko kolumnę planu z zestawu faktów (`TABELA`); wiersz wsparcia telefonicznego znika w planie `Basic` („—”). Dopisek w lit. a dotyczy planów od `Standard`. Lit. c dotyczy tylko planu `Premium`, lit. d tylko klienta z dostawą ekspresową; obie mają domyślną zaślepkę `numer`, więc litery się nie przesuwają. Lit. b prowadzi odnośnikiem do kotwicy sekcji 2.
- **Sekcja 2**: trzy gałęzie według sposobu dostawy; `zaślepka: brak` nic nie zmienia, bo gałąź `W PRZECIWNYM RAZIE` istnieje zawsze, a zaślepka `numer` wymagałaby jednostki z oznaczeniem (IMD-602).
- **Sekcja 3**: cała sekcja dla klientów z co najmniej jednym dodatkiem; wiersze niewykupionych dodatków zostają z zaślepką w komórce (`numer`), bo pozycje 3.1 i 3.2 są numerowane.

### 21.2 Ustawienia, słownik i zestawy faktów

```json itamd-ustawienia id=set-catalogue plik=examples/itamd.json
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

```json itamd-slownik id=voc-catalogue ustawienia=set-catalogue plik=examples/itamd-vocabulary.json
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

Klient w planie `Basic` z pakowaniem na prezent i odbiorem w punkcie:

```json itamd-fakty id=facts-basic plik=examples/facts-basic.json
{
  "plan": "Basic",
  "express": false,
  "gift_wrap": true,
  "insurance": false,
  "delivery": "Pickup"
}
```

Klient w planie `Premium` z dostawą ekspresową i ubezpieczeniem, który wybiera sposób dostawy przy każdym zamówieniu:

```json itamd-fakty id=facts-premium plik=examples/facts-premium.json
{
  "plan": "Premium",
  "express": true,
  "gift_wrap": false,
  "insurance": true,
  "delivery": ""
}
```

### 21.3 Egzemplarz dla planu Basic

```markdown itamd-egzemplarz zrodlo=katalog fakty=facts-basic slownik=voc-catalogue ustawienia=set-catalogue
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

### 21.4 Egzemplarz dla planu Premium

```markdown itamd-egzemplarz zrodlo=katalog fakty=facts-premium slownik=voc-catalogue ustawienia=set-catalogue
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

### 21.5 To samo źródło z angielskimi słowami kluczowymi

`catalogue.md` różni się od `katalog.md` tylko słowami kluczowymi i opcjami. Z tymi samymi ustawieniami daje ten sam egzemplarz (zaślepki pochodzą z ustawień, więc nie zależą od języka):

```markdown itamd id=catalogue oczekuj=ok slownik=voc-catalogue ustawienia=set-catalogue plik=examples/catalogue.md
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

```markdown itamd-egzemplarz zrodlo=catalogue fakty=facts-basic slownik=voc-catalogue ustawienia=set-catalogue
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

### 21.6 To samo źródło bez kompilacji

md2docx bez `--itamd-profile` (albo md2html `--strip-notes`) usuwa dyrektywy, ale zostawia tekst **wszystkich** gałęzi: wszystkie kolumny planów, lit. c i d, wszystkie trzy opisy dostawy i oba wiersze dodatków, i ostrzega, że wynik jest źródłem. Taki dokument nadaje się do przeglądu treści, ale nie jest egzemplarzem dla klienta. Tak wygląda to na mniejszym przykładzie z 4.3:

```markdown itamd-bez-dyrektyw zrodlo=pair-pl
4. **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.

Zamówienie zapakujemy na prezentwyślemy w kartonie.
```

---

## 22. Zgodność implementacji

| Implementacja | Rola | Stan względem ITA-MD 1.2 |
|---|---|---|
| md-files 0.7.0 (`md-core`, mdread, md2html, md2docx) | kompilator, przeglądarka, konwerter | zgodna; przykłady tego podręcznika (polskiego i angielskiego) są jej testami |

Inne implementacje (np. generatory dokumentów w innych projektach) są zgodne, gdy dla każdego przykładu tego podręcznika dają ten sam wynik: te same kody diagnostyk, ten sam tekst po usunięciu dyrektyw i bajtowo ten sam egzemplarz.

**Typowe odstępstwa implementacji**, przed którymi chroni zestaw przykładów:

1. **Kod nie jest wyłączony.** Dyrektywy we fragmentach kodu są oceniane i usuwane. Standard: 4.9.
2. **Linia z dwiema spacjami po `>`** (`>  🔀 ⟦W PRZECIWNYM RAZIE⟧`) przechodzi kontrolę i zostaje w egzemplarzu. Standard: IMD-004.
3. **Kolejność dyrektyw w linii** nie jest sprawdzana (liczy się tylko `JEŻELI` i `KONIEC`), więc `⟦KONIEC⟧ … ⟦JEŻELI …⟧` przechodzi. Standard: IMD-201, IMD-202.
4. **Zbędne wyrażenia i opcje są pomijane po cichu**: `⟦KONIEC express⟧`, zaślepka przy `ALBO JEŻELI` albo przy dyrektywie w linii. Standard: IMD-011, IMD-008.
5. **`WIERSZ` poza pierwszą komórką** jest traktowany jak dyrektywa wiersza (przy fałszywym warunku znika cały wiersz). Standard: IMD-301.
6. **Łańcuch porównań** (`Basic < plan < Premium`) jest przyjmowany. Standard: IMD-401.
7. **Brak spacji między 🔀 a `⟦`** jest przyjmowany jako poprawna linia blokowa. Standard: IMD-004.
8. **Tylko jeden język słów kluczowych** albo zaślepki domyślne w złym języku. Standard: 4.3, 13.2.
9. **Kotwice zmieniane albo usuwane przez kompilator** albo zaślepka, która zachowuje kotwicę jednostki. Standard: 12.3.

---

## 23. Słowniczek

| Pojęcie | Znaczenie |
|---|---|
| **blok** | fragment źródła od `⟦JEŻELI⟧` do `⟦KONIEC⟧` w liniach dyrektyw blokowych |
| **dyrektywa** | instrukcja w nawiasach `⟦ ⟧`: blokowa, w linii, wiersza albo tabeli |
| **egzemplarz** | wynik kompilacji źródła dla jednego zestawu faktów; dokument dla jednej konfiguracji |
| **fail closed** | zasada, że kompilator przy jakimkolwiek błędzie nie wytwarza wyniku |
| **fakt** | nazwana wartość konfiguracji, której może użyć wyrażenie; identyfikator od małej litery |
| **gałąź** | część bloku albo grupy w linii po `JEŻELI`, `ALBO JEŻELI` albo `W PRZECIWNYM RAZIE` |
| **jednostka redakcyjna** | ustęp, punkt, litera, pozycja albo paragraf z oznaczeniem |
| **kompilator** | narzędzie, które ocenia dyrektywy i wytwarza egzemplarz |
| **konwerter bez kompilacji** | narzędzie, które usuwa dyrektywy, zostawiając wszystkie gałęzie (wynik nie jest egzemplarzem) |
| **kotwica** | stały identyfikator jednostki, `{#id}` na początku jej tekstu |
| **linia blokowa** | linia `> 🔀 ⟦…⟧` z dyrektywą blokową albo tabeli |
| **notatka robocza** | cytat zaczynający się od emoji; widoczny w źródle, usuwany z dokumentu wynikowego |
| **odnośnik wewnętrzny** | odnośnik `[tekst](#id)` do kotwicy w tym samym dokumencie |
| **oznaczenie** | numer albo litera jednostki (`A4.`, `§ 1a.`, `6.`, `a.`), które zostaje w zaślepce |
| **plik ustawień** | plik `itamd.json` projektu: zaślepki, poziomy, stałe |
| **porządkowanie** | ostatni przebieg kompilacji (13.6) |
| **postać kanoniczna** | zapis dyrektywy z pojedynczymi spacjami i opcjami w języku słowa kluczowego (4.6) |
| **poziom** | wartość z uporządkowanej listy w ustawieniach (np. `Basic` < `Standard` < `Premium`); jedyne wartości z kolejnością |
| **profil** | w narzędziach md-files: zestaw faktów jednej konfiguracji |
| **przebieg** | jeden etap kompilacji (rozdział 14) |
| **przeglądarka** | narzędzie, które pokazuje źródło ze wszystkimi gałęziami |
| **słownik faktów** | plik `itamd-vocabulary.json` albo `itamd-slownik.json` projektu: jakie fakty istnieją, jakiego typu, z jakimi etykietami |
| **stała** | identyfikator od wielkiej litery (np. `Premium`, `Courier`); jego wartością jest jego nazwa |
| **tekst bez znaczników** | tekst bez kotwic, z odnośnikami zamienionymi na ich tekst (`plain`, 12.3) |
| **źródło** | plik `.md` z dyrektywami (i notatkami), z którego kompiluje się egzemplarze |
| **zaślepka** | to, co zostaje po jednostce bez zastosowania: oznaczenie i zdanie zaślepki albo komórka z tekstem zaślepki |
| **zestaw faktów** | obiekt JSON z wartościami faktów jednej konfiguracji |

---

## 24. Ściąga

| Cel | Zapis polski | Zapis angielski |
|---|---|---|
| warunkowy blok | `> 🔀 ⟦JEŻELI wyrażenie⟧` + pusta linia … `> 🔀 ⟦KONIEC⟧` + pusta linia | `> 🔀 ⟦IF wyrażenie⟧` … `> 🔀 ⟦END⟧` |
| warunkowy blok z tytułem w zaślepce | `> 🔀 ⟦JEŻELI wyrażenie · zaślepka: tytuł⟧` | `> 🔀 ⟦IF wyrażenie · stub: title⟧` |
| warunkowy fragment bez śladu | `> 🔀 ⟦JEŻELI wyrażenie · zaślepka: brak⟧` | `> 🔀 ⟦IF wyrażenie · stub: none⟧` |
| kolejna gałąź bloku | `> 🔀 ⟦ALBO JEŻELI wyrażenie⟧` | `> 🔀 ⟦ELSE IF wyrażenie⟧` |
| gałąź „w pozostałych przypadkach” | `> 🔀 ⟦W PRZECIWNYM RAZIE⟧` | `> 🔀 ⟦ELSE⟧` |
| fragment zdania | `⟦JEŻELI wyrażenie⟧tekst⟦W PRZECIWNYM RAZIE⟧inny tekst⟦KONIEC⟧` | `⟦IF wyrażenie⟧tekst⟦ELSE⟧inny tekst⟦END⟧` |
| warunkowy wiersz tabeli | `\| ⟦WIERSZ wyrażenie⟧treść \| … \|` | `\| ⟦ROW wyrażenie⟧treść \| … \|` |
| wiersz z zaślepką | `\| ⟦WIERSZ wyrażenie · zaślepka: numer⟧**5.1** \| … \|` | `\| ⟦ROW wyrażenie · stub: number⟧**5.1** \| … \|` |
| tabela z kolumną poziomu konfiguracji | `> 🔀 ⟦TABELA · kolumny: poziom⟧` + pusta linia + tabela | `> 🔀 ⟦TABLE · columns: level⟧` |
| kotwica i odnośnik | `## {#returns} 5. Zwroty` … `[zwroty](#returns)` | to samo |
| plan od `Standard` | `plan >= Standard` | to samo |
| jedna z wartości | `support in [Phone, Dedicated]` | to samo |
| oba dodatki | `gift_wrap and insurance` | to samo |
| ekspres bez pakowania | `express and not gift_wrap` | to samo |
| poziomy, zaślepki, stałe | `itamd.json` (rozdział 10) | to samo |
