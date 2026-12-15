# Regulamin sklepu z przykładu

Dokument ITA-MD 1.0: polskie słowa kluczowe, fakty logiczne i wyliczeniowe, bez poziomów, bez zaślepek, bez kotwic i odnośników. ITA-MD 1.0 nie miało stałych spoza wbudowanej listy, więc sposób płatności porównujemy z faktami `karta` i `przelew`.

## 1. Zamówienia

1. Zamówienie składasz w sklepie internetowym⟦JEŻELI telefon⟧ albo przez telefon⟦KONIEC⟧.
2. Płacisz ⟦JEŻELI platnosc == karta⟧kartą⟦ALBO JEŻELI platnosc == przelew⟧przelewem⟦W PRZECIWNYM RAZIE⟧przy odbiorze⟦KONIEC⟧.

> 🔀 ⟦JEŻELI ekspres · zaślepka: brak⟧

3. **Dostawa ekspresowa.** Paczkę wysyłamy w dniu zamówienia.
> 🔀 ⟦KONIEC⟧

> 🔀 ⟦JEŻELI prezent · zaślepka: brak⟧

## 2. Pakowanie na prezent

Pakujemy zamówienie w ozdobny papier⟦JEŻELI ekspres⟧, także przy dostawie ekspresowej⟦KONIEC⟧.

> 🔀 ⟦JEŻELI platnosc == karta · zaślepka: brak⟧

Do paczki dodajemy kartkę z życzeniami.
> 🔀 ⟦KONIEC⟧

> 🔀 ⟦KONIEC⟧

## 3. Cennik

| Usługa | Cena |
|---|---|
| Dostawa zwykła | 10 zł |
| ⟦WIERSZ ekspres⟧Dostawa ekspresowa | 25 zł |
| ⟦WIERSZ prezent⟧Pakowanie na prezent | 5 zł |

## 4. Zwroty

> 🔀 ⟦JEŻELI platnosc == przelew · zaślepka: brak⟧

Zwrot pieniędzy przelewem w ciągu 14 dni.
> 🔀 ⟦ALBO JEŻELI platnosc == karta⟧

Zwrot pieniędzy na kartę w ciągu 14 dni.
> 🔀 ⟦W PRZECIWNYM RAZIE⟧

Zwrot pieniędzy przekazem pocztowym.
> 🔀 ⟦KONIEC⟧

W kodzie dyrektywa jest zwykłym tekstem: `⟦JEŻELI ekspres⟧tak⟦KONIEC⟧`.
