# The body (specification, 27 Nov 2026)

Step 2 of `PROGRAMME.md` section 8 and rung 0 of its ladder. Written by the lead from
`research/12` and `research/14`. The builder may choose data layouts and names. The builder may
tune only constants marked **[tune]**, and only to meet the bench in section 9. Every other rule,
formula and constant is fixed here. A gap or contradiction is reported, not filled.

Markers on constants: **[read]** a reader opened the source; **[calc]** worked from read
sources; **[memory]** recalled, not opened; **[tune]** no source, set by us and to be checked.

## 1. Why the body changes

The pen's body has one energy store capped at 24,000 kJ, cold felt below a fixed 18 °C, a rest
below basal rate that no warm animal has, food that turns to energy at once, and water unrelated
to food or heat. Winter failed on those numbers (measured 26 Nov: lying still cost 1,750 kJ a
day against a store of 12,500). Research 12 says the slope of our cold cost is right and its
threshold is wrong, and that the store must follow body size and season.

The aim is a body whose whole budget follows from its mass, its coat, its food and a few
inherited set-points, so that a body of any size inherits a consistent budget with no new rule.

## 2. What it is built on, and what was not chosen

**Chosen:** a budget of measured terms in real units (after Sibly et al. 2013), with heat by
the Scholander–Irving rule, and the body split into lean tissue and fat (after Molnár's polar
bear model).

| Not chosen | Reason |
|---|---|
| DEB's abstract reserve | The reserve is 92% of a fox's mass in its own tables; it is not fat, so winter fattening cannot be read from it [read, 12 §1.1] |
| Sibly's "dead when reserves run out" | Wrong for mammals: the late phase of protein loss is reversible on refeeding; rats and dogs died at 40 to 50% loss of body mass [read, 14 item 5] |
| Fat and lean burned in a fixed ratio (Molnár) | The lean share falls as fat rises (2 to 10% of fasting energy in adapted species, rising at the end) [14 item 8]; a fixed ratio misses the late phase. Cost of our choice: one more constant |
| The human rule 10.4/(10.4 + fat kg) | Its constant is in kilograms of a human body; it gives 95% lean at 6 kg [calc] |
| A full heat balance (NicheMapR) | Needs fur depth, sun, wind and surface temperatures the pen's land does not have |
| Walking paid per metre | At 6 kg it is 36 J a metre [calc, 12 §8]; a pen cell is 1 m and a tick is a minute, so a minute's travel would cost 0.04 kJ against 0.78 for merely living. A minute of moving in the pen stands for a minute up and foraging, so it is paid as a multiple of basal rate |
| A separate cap on energy taken in a day | It follows from gut room and digestion time (section 6); a second rule would hide the first |
| A rest below basal rate | Below basal needs a lowered body temperature (torpor), which is Part B |
| Keeping the old body behind a flag | Two bodies through every rule doubles the code; git keeps the old one. Its numbers are recorded before the change (section 10) |

## 3. Scope

**Part A, built now:** lean and fat, basal rate, activity, heat and cold, overheating, coat,
the day-length clock, gut and digestion, water, starvation, death.

**Part B, specified later, not built now:** growth from birth, breeding and milk, ageing,
torpor. Leave room for them; do not invent them. One question for Part B is recorded here so it
is not lost: a pen year is 60 days, so days are real days for energy while a life measured in
real days would last 900 pen days. The lead's proposal is to speed growth and ageing by 365/60
and nothing else. Not decided.

The seven needs keep their names and number (energy, water, damage, tired, alone, cold, full).
Tired, alone and damage keep today's rules.

## 4. State of one animal

| Quantity | Unit | Founder value | Notes |
|---|---|---|---|
| Lean mass now, `L` | kg | `L_full` | falls in starvation, is rebuilt when fed |
| Full lean mass, `L_full` | kg | 0.9 × `body_weight` (the parts' weights are the whole body at average fat) | fixed for an adult. Founders: 0.9 × 6.79 = 6.11. The sums and the bench below use a reference animal of 5.4 (6 kg whole), not the founder |
| Fat, `F` | kJ | 0.11 × `L_full` × 33,500 | adipose tissue holds 33.5 kJ/g [read, 12 §3.7] |
| Gut: dry matter `g`, energy `e_g`, water `w_g`, mean digestion time `tau` | kg, kJ, L, min | empty | section 6 |
| Water deficit, `d_w` | L | 0 | 0 is fully watered |
| Coat, `I` | 0.68 to 1 | 1 | multiplies heat loss; 0.68 is a full winter coat |
| Fat target share, `f_now` | share of lean mass | `f_lo` | moves with day length |

Derived when the animal is made and then at the first minute of each day, with `M_ref = L / 0.9` (lean mass plus average fat):

- **Basal rate** `B = 293 × M_ref^0.75` kJ a day [Kleiber, as 12 §2.2 takes it from file 04]. At 5.4 kg lean: 1,123.
- **Lowest heat loss per degree** `C0 = 13.23 × M_ref^0.5` kJ a day per °C. This is Aschoff's
  resting line (0.493 × g^0.481) refitted to an exponent of one half, which is Herreid and
  Kessel's [read, 12 §2.2; refit calc]. At 6 kg: 32.4, the same as Aschoff's.
- Powers are taken with square roots only (`x^0.75 = sqrt(x) × sqrt(sqrt(x))`), so every
  platform gives the same number.

Gut room and the water limits use this daily `M_ref`. Total mass `M = L + F / 33,500` kg. Body temperature `Tb = 38` °C, fixed in Part A.

Inherited set-points (genes later; the same for all founders now): `f_lo = 0.11`,
`f_hi = 0.33`, critical day length `D_c`, width `D_w`, lean share in fasting `p_lo = 0.06`.

## 5. Spending, heat and cold (every minute; daily rates are divided by 1,440)

**Activity.** `A = k × B`, with `k = 1` at rest, `2` for any act that is not moving, `3` for
moving. These are today's ratios (0.85, 1.7, 2.55 kJ a minute). Moving is further multiplied by
`(M + weight held) / M_ref`, so fat and loads cost what they weigh. Today's rule that fat above
a line adds a tenth to moving is removed. **[memory: foraging costs 2 to 4 times basal; the
field rate at 6 kg is 2,860 kJ a day, 2.5 times basal, read 12 §5.2]**

**Heat loss per degree now.** `C = C0 × I × k_act × k_wet × k_huddle`
- `k_act = 1.5` unless at rest [read, Aschoff's active line is 52% higher].
- `k_wet = 1.5` while wet **[tune; no source read]**.
- `k_huddle = 1 − 0.12 × n`, `n` = other animals at rest within one cell, counted to 3, and
  only while this animal rests [snippet, 12 §2.4: huddling saves 6 to 53% of resting spending;
  four voles saved 36%. Below the cold line spending equals heat loss, so the saving is put there].

**Local temperature.** `T = air + 4 × cover` °C, cover being the cell's cover from 0 to 0.9
**[tune]**. Cover keeps rain off as it does today. Today's "felt temperature" rule is removed.

**Cold.** Heat needed is `H = C × (Tb − T)`. Energy spent this minute is
`max(A, min(H, 5 × B))`: heat-making stops at 5 times basal [snippet, 12 §5.3: sustained
ceilings 2.5 to 5 times basal]; activity is always paid in full, even above that.
- The **cold need** is `(H − A) / B`, held between 0 and 1.
- If `H > 5 × B` the animal cannot make the heat: damage rises by 0.5 a day for each `B` of
  shortfall **[tune]**. The pen's present climate never reaches this.

**Overheating.** The most heat the body can shed per degree is `C_max = 4.3 × C`
**[tune: set so a resting 6 kg animal in a summer coat starts to pant at 30 °C; memory]**. If
`A > C_max × (Tb − T)`, the surplus leaves as water: 1 ml for each 2.43 kJ [memory, latent
heat]. This is the cost of a thick coat and of working at midday. There is no "hot" need; the
animal feels it as thirst. (Recorded as a gap: an eighth need may be wanted later.)

## 6. Gut, food and digestion

Each food material has three amounts in place of today's energy per fresh gram: energy per gram
of dry matter, share of water, and hours to digest. An item's fresh weight stays what the pen
has today, and harm per fresh gram stays as it is. Tuber, cap and comb take the nearest of
Nagy's diet classes; that match is the lead's choice, not a measurement.

| Pen food | kJ per g dry [read, Nagy 2001, 12 §5.2] | Water share [read, 12 §4.2 unless marked] | Hours to digest |
|---|---|---|---|
| fruit, berry (two materials, the same amounts) | 6.6 | 0.73 | 4 **[tune]** |
| rotten pulp | 2.2 **[tune]** | 0.73 | 4 **[tune]** |
| nut kernel | 16.9 | 0.10 | 8 **[tune]** |
| grub, hopper | 18.7 | 0.66 | 4 **[tune]** |
| leaf | 11.5 | 0.67 | 15 [calc: 14.8 h retention at 6 kg, 12 §5.1] |
| tuber | 14.0 | 0.75 [memory] | 8 **[tune]** |
| cap | 10.0 | 0.90 [memory] | 6 **[tune]** |
| comb | 16.0 | 0.20 [memory] | 2 **[tune]** |

- A tuft's tough stalk keeps no energy, takes no room and passes out as it does today. Flesh
  is not a food yet and gets no amounts.
- **Room.** The gut holds dry matter up to `0.026 × M_ref` kg (156 g at 6 kg) [calc, 12 §5.1].
  Eating is refused when the item's dry matter does not fit. The **full need** is `g` over
  that room. Water in food takes no room.
- **Eating** adds the item's dry matter, energy and water to the gut and moves `tau` to the
  dry-matter-weighted mean of what is now inside.
- **Digesting.** Each minute the share `1 / tau` of `g`, `e_g` and `w_g` leaves the gut. The
  energy goes to the budget (section 7) and the water lowers `d_w`.
- What this gives [calc]: a gut kept full of leaves yields 2,900 kJ a day (2.6 times basal),
  of fruit 6,200, of kernels 7,900 (7 times basal, the short-term ceiling in 12 §5.3).

## 7. Fat, lean tissue and starvation (every minute)

`net = energy digested − energy spent`.

- **Surplus.** If `L < L_full`, lean is rebuilt first, at no more than 1% of `L_full` a day
  **[tune]**, each gram costing 13 kJ (7 held in it and about 6 to make it) [read, 14 §5]. Of
  the rest, 73% becomes fat and 27% is lost in laying it down [read, 14 §5: 54 kJ spent for
  each gram that holds 39.3]. Fat cannot
  pass `0.8 × L_full × 33,500` kJ [calc from 14 item 3: badgers nearly double in autumn];
  surplus beyond that is lost as heat.
- **Shortfall.** A share `p` comes from lean tissue at 4.0 kJ a gram [calc, 14 item 7] and the
  rest from fat. `p = p_lo` while fat is above the line `F_c = 0.03 × L_full × 33,500`;
  below it `p = 1 − (1 − p_lo) × F / F_c` **[tune: line and shape; 14 items 5, 8]**. Fat so
  thins out without ever reaching nothing.
- **Weakness.** Every part's strength as a mover is multiplied by `L / L_full`.
- **Death by starving** when `L < 0.6 × L_full` [calc from 14 item 5: death at 40 to 50% of
  body mass lost, of which fat is about a tenth].

**The energy need** is `(F_t + B − F − e_g) / (4 × B)`, held between 0 and 1, where
`F_t = f_now × L_full × 33,500` is the fat target and `B` is a day's basal spending. Food in
the gut counts, so eating eases hunger at once, as it does today and as it does in animals.
So an animal on its target with an empty gut is a quarter hungry, one fruit eases it by 0.04,
and hunger is full after about two and a half days' shortfall.

*Changed 27 Nov after the first run.* The first form, `1 − (F + e_g) / F_t`, measured hunger
on the scale of the whole fat store. Measured on seeds 1 and 2: founders began at 0 hunger,
were at 0.19 on day 5 and 0.53 on day 15, a whole fruit eased it by 0.008, and the animals
rested 1,000 minutes a day with the gut at 0.13 of full while about 130 fruit a day rotted on
the ground. That was the lead's error in the scale, not the land or the mind. Hunger in
animals follows the last days' balance, with the fat store moving the target slowly.

**Edits allowed outside the body's own code,** and only these: wherever the table mind reads a
body amount (`mind.rs` near 820 to 840, 1130, 1210, 1245, 1371) it reads the new body's
equal instead (its needs, the resting rates of spending and water, gut emptying, the fat cap);
and the boundary's inner senses read the local temperature `T` for felt temperature, the full
need for gut fill, and `D` for daylight minutes. What crosses the boundary does not change.

## 8. Water, the day-length clock and the coat

**Water.** Each minute `d_w` rises by 0.21 ml for each kJ spent and falls by 0.03 ml for each
kJ spent (water made by burning fuel) [both calc, 12 §4.2 and §4.5: a 6 kg plant-eater on
green food needs about 0.6 L a day and barely drinks]. Overheating adds to it (section 5).
Digested food water and drinking lower it; a drink is at most 0.2 L and never more than the
deficit, and takes no gut room. The
**water need** is `d_w / (0.10 × M_ref)`, held to 1. **Death by thirst** at
`d_w ≥ 0.15 × M_ref` [memory: 10 to 20% of body mass; 14 §8 has about 18% as a snippet].

**Clock.** The pen's light runs from 06:00 to 18:00 all year, and that stays so in this step
(light on the land is the land's to change, later). The year's signal is an inner amount:
`D = 720 + 240 × tri`, where `tri` runs in straight lines from +1 on the middle day of summer
to −1 on the middle day of winter (the middles `day_mean` uses). In the small pen, which has
no seasons, `D` stays at 960; the rest of the new body applies there as in the big pen. Founders: `D_c = 720`, `D_w = 240`. Let
`s = (D_c − D) / D_w`, held between 0 and 1.

- **Fat target.** While days are shortening the target share is `f_lo + (f_hi − f_lo) × s`;
  while they lengthen it is `f_lo`. `f_now` moves toward it by at most `(f_hi − f_lo) / 5` a
  day. [snippet, 12 §3.5: day length, not food or cold, drives fat and coat.] So appetite rises
  through autumn and falls away after midwinter, as it does in wintering mammals.
- **Coat.** The coat's target is `1 − 0.32 × s` in both halves of the year [read: hares, −32%].
  `I` moves toward it by at most `0.32 / 6` a day **[tune]**. With the founders' values neither
  this limit nor the fat target's ever binds; they matter once the set-points are inherited.

## 9. The bench: what the builder runs, and what the lead expects (written before any run)

A new command, `body`, runs the reference animal (5.4 kg lean, 6 kg whole, founder set-points)
with no mind through fixed scripts and prints one table. An independent reviewer reworked the
sums by hand on 27 Nov, before the costs of laying down fat and lean were added; rows 9 to 11
are the ones those costs can move. A row outside its band
is reported as a miss, not tuned away, unless a **[tune]** constant in its own section fixes it.

| # | Script | Expected |
|---|---|---|
| 1 | At rest, summer coat, dry, no cover, air from −20 to 35 °C in steps of 5 | 1,123 kJ a day from 5 to 25 °C; rising 32.4 per degree below 3.3 °C (1,879 at −20, 1,555 at −10); water lost to heat under 10 ml a day at 30 °C and more at 35 |
| 2 | The same in a full winter coat | flat down to −13 °C; 1,278 at −20 |
| 3 | Moving all day, summer coat, air 28 °C | water lost to heat 0.50 to 0.56 L a day |
| 4 | Fast at rest, 15 °C, water given | fat reaches the line `F_c` on day 13 to 15; death by starving on day 23 to 29; mass lost at death 40 to 50% of the starting 6 kg |
| 5 | No water, at rest, 15 °C, no food | death by thirst on day 4 to 5 |
| 6 | No water, moving 12 h a day, 15 °C | death on day 2 to 3 |
| 7 | Gut topped up to full every minute for a day (by weight, not by whole items): leaves; fruit; kernels | 2,750 to 3,050; 5,900 to 6,500; 7,500 to 8,300 kJ digested |
| 8 | Sizes: `M_ref` 0.01, 6 and 100 kg at rest, summer coat | basal 9.3, 1,123, 9,266 kJ a day; cold begins near 31, 3, −32 °C |
| 9 | Winter with no food: 15 days, air 2 °C swinging 6 either way, winter coat, 6 h moving a day, starting at 25% fat by mass | spends a mean of 1,700 to 1,850 a day (the fat is carried; later days fall below as fat and lean go); alive at the end with 14 to 18% fat |
| 10 | Row 9 starting at 10% fat | fat under the line `F_c` by day 9 to 11; alive on day 15 but wasted, lean between 0.65 and 0.80 of full |
| 11 | Clock over a year, fed to hunger: record `f_now` and `I` each day | `f_now` at 0.11 through spring and summer, rising in a straight line to 0.33 at midwinter, back to 0.11 within 5 days after; `I` 1.0 at midsummer, 0.68 at midwinter |

The fifteen hashes of the boundary build change here, by design. Also to pass: the same seed twice gives the same hash; `cargo run --release -p fickle -- check`
passes; `--minds random` and `--minds still` still run and the act log is whole; the big pen
with 12 table minds over 20 days is no more than 5% slower than before.

## 10. Numbers to bring back (no pass mark; the lead reads them)

Before the change, on the old body: big pen, 12 table minds, 60 days, seeds 1 to 5: alive at
the end of each season, mean store at the end of each season, a mean day's spending split
(rest, moving, acts, cold) and eating by food kind, per season.

After the change, the same table, with fat as a share of mass, lean as a share of full, and
water lost to heat. Also: each food kind's energy per item before and after; and the land's
whole yield in kJ a day by season, set beside 12 animals × 2,000.

The lead's expectations, written now:
1. A summer day's spending lies between 1,900 and 2,900 kJ.
2. Cold costs a coated animal under 100 kJ a day in the pen's winter. Winter's bite is food.
3. Mean fat at the end of autumn is above the end of summer in at least 4 of 5 seeds, because
   hunger now follows the day-length target.
4. Guess, held loosely because each food's energy changes: at least 8 of 12 alive at winter's
   end. If the land yields less than 12 × 2,000 kJ a day in summer, the land is short and its
   amounts are the lead's to set next, not the builder's.

## 10a. After the first build (7b9626c) and its review

All eleven bench rows were in band at the first run with no constant tuned, and an independent
reviewer found no formula or constant differing from this file. Of the four expectations
above: 1 just missed (1,805), 2 held (16 to 19 kJ), 3 and 4 failed (fat fell from summer to
autumn on 5 of 5 seeds; 13 of 60 alive at winter's end). The cause was the scale of the energy
need (section 7, now changed).

Rulings on the builder's choices: the small pen's air is 20 °C; winter's middle day counts as
still shortening; strength is rescaled once a day; a gut holding under 0.1 mg is emptied. To
fix: animals get wet in the small pen as in the big one; bench row 6 also checks the death is
by thirst, and row 2 also checks −15 °C costs more than basal.

Expectations for the run with the changed energy need, written before it (big pen, 12 table
minds, seeds 1 to 5, 60 days):
1. A summer day's eating is at least 1,700 kJ and the gut's mean fill is above 0.25.
2. Fat at the end of summer is at least 0.9 of the target.
3. Fat is higher at the end of autumn than at the end of summer in at least 4 of 5 seeds.
4. Held loosely: at least 6 of 12 alive at winter's end. Winter offers no food on this land,
   so this rests on how much fat autumn allows.

## 11. Not to be touched

The table mind's rules, apart from where it reads the body's needs; the boundary and its
interface; the land's amounts and seasons; `core/`; `web/`; `WORK-STATE.md`.

## 12. The run with the changed energy need (21eb808)

Bench 11 of 11. Big pen, 12 table minds, seeds 1 to 5, one year, against section 10a:
1. Held: a summer day's eating is 2,269 kJ (gut fill is not in any report, so that half is unread).
2. Held, by estimate: fat at the end of summer is about 0.94 of the target.
3. Failed: fat is lower at the end of autumn than at the end of summer on 5 of 5 seeds
   (0.094 to 0.076 of mass). In autumn moving costs 1,815 kJ a day against 918 in summer.
4. Held: 47 of 60 alive at winter's end (the first build had 13, the old body 2). 28 of 60
   are alive after spring; 18 starve in spring.

Not known: why autumn loses fat. Hunger stands at full all autumn because the target rises by
about 3,000 kJ a day, faster than any animal can eat; whether the loss is the old mind running
about on full hunger, or autumn's food costing more to get than it gives, the numbers gathered
do not say. The body is not changed again for this. The hand-written forager of the test set
answers it: if that one fattens in autumn, the fault is the old mind's.
