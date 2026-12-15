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
