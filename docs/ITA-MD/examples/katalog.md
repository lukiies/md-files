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
