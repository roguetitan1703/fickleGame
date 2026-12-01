//! brain-a (docs/research/26-agent-a-plan.md, Agent A of docs/ML-TASK.md section 4.1): a predictor learned in life of
//! what an act will do to the body, and a chooser that weighs those predictions by the drive of the moment.
//!
//! The predictor has two parts, mixed by how much evidence each has:
//! - the slow part: for each act, a weighted sum over the amounts of the target row, of what the acting part holds, of
//!   the part, of the body and (for a walk to a remembered place) of the place. Each amount is squashed,
//!   (x/s)/(1+|x/s|) with s from the inborn list, and spread over overlapping bumps. There are two copies whose bumps are
//!   shifted half a spacing; their mean is the guess and their disagreement says how far to trust it.
//! - the fast part: a memory keyed on the look of the target (colour, smell), the act, the part, whether the target lies
//!   beyond the part's reach and the look of what the part holds. It keeps a running mean of how far every outcome
//!   alike fell from the slow part's guess (a residual), a count n and the spread of the reading changes' residuals. A
//!   residual larger than KAPPA spreads cuts n back to C0.
//! The guess is slow + n / (n + KB) x the residual.
//!
//! What is guessed: the next outcome (change of reserve, water, damage, tiredness, cold; whether the thing changed; the
//! share the act reached; whether something is newly held) and, learned by temporal difference from the next option
//! chosen, the discounted change of reserve, water and damage after the act, over about H_ROOT^2 minutes, and the
//! discounted novelty met after it.
//!
//! The chooser: value = S x sum over reserve, water, damage of A x predicted change / distance to the death line
//! (reserve's line is 0), minus tiredness and cold in straight lines, plus V_CHANGED x the chance of changing the thing,
//! plus a novelty bonus BETA / (1 + n)^2, plus the predicted novelty to come, plus DIS x the copies' disagreement on gains.
//! Damage is read pessimistically (plus the disagreement). With chance EPS^2 a seeded draw picks an option at random.
//!
//! Long memory: up to NPLACE places (own position from birth, inner senses 7 and 8), written when an act brings a gain
//! valued above W_PLACE; each is offered as a walk there, valued by the same predictor.
//!
//! Rare events: the fast part; and each decision NREPLAY moments are learned again from a store kept in two halves,
//! moments where something happened (a gain, a harm, a thing changed) and ordinary ones.
//!
//! Every number but sizes comes from the inborn list (`I_*`, at most 64); in code only 0, 1, 2, a half and the guard
//! 1/256. The brain reads only `crate::boundary`. Its counts for diagnosis (`tallies`) change nothing it does.

use crate::boundary::{Cause, Choice, Draws, Meter, Mind, OptionWhy, Outcome, Row24, Senses, Which};

thread_local! {
    /// MEASURING only (opening print, FICKLE_OPEN=1): the last decision's extra numbers per offered option, made by
    /// `decide` and read by the `explain` that follows it; kept per brain (by its address), since the boundary may ask a
    /// sampled copy of the mind between the two
    static OPEN_MEAS: std::cell::RefCell<std::collections::HashMap<usize, Vec<Vec<(&'static str, f64)>>>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

pub const NAME: &str = "brain-a";
/// The same brain, whose learning freeze (`freeze_learning`) also stops the places (diagnosis: places counted as learned).
pub const NAME_PF: &str = "brain-a-pf";
/// The same brain, whose learning freeze also stops the places and the blocks met (both counted as learned).
pub const NAME_PVF: &str = "brain-a-pvf";
/// The same brain, whose learning freeze leaves places and blocks met written as `brain-a` does, and goes on counting how
/// often each act (by its key) has been done, read only by the pull to try what is new (novelty, optimism, the worth of
/// changing a thing); every guess stays frozen (the lead's measurement 2, 30 Nov).
pub const NAME_N: &str = "brain-a-n";
/// The remedy round (the lead, 30 Nov): the fast memory keeps, per slot, the act's own outcome itself (the running mean of
/// each of the next outcome's figures), not its difference from the slow part's guess; the guess of the act's own change
/// is w x the record + (1 - w) x the slow part, w = n / (n + KB). What follows the act is kept as before. Its learning
/// freeze is `brain-a`'s.
pub const NAME_REC: &str = "brain-a-rec";
/// DIAGNOSTIC ARMS, not candidates (the lead, 30 Nov: each pushes an act by hand, which the sheet forbids in a real brain;
/// they measure a ceiling): `brain-a-rec` plus a hand rule applied after it has valued its options (`hand_rule`). M "moves
/// on", P "goes to it", MP both (P first).
pub const NAME_REC_M: &str = "brain-a-rec-m";
pub const NAME_REC_P: &str = "brain-a-rec-p";
pub const NAME_REC_MP: &str = "brain-a-rec-mp";
/// DIAGNOSTIC ARM S, "keeps going", not a candidate (the lead, 30 Nov): `brain-a-rec`, except that when its own choice is
/// rest, its light reading is above a half and its fullness reading under a half, it does the move-on option instead (the
/// best valued if several; when none is offered the rest stands).
pub const NAME_REC_S: &str = "brain-a-rec-s";
/// ARM K, "keeps at it" (the lead, 30 Nov): `brain-a-rec`, except that a random pick also draws a stretch length L = the
/// whole part of 1/u (at most `LMAX`), and at each of the next L - 1 decisions an option with the picked option's memory
/// key is taken if one is offered (the stretch ends at the first decision with none); no fresh random pick is drawn while
/// a stretch runs. Values, learning and records are brain-a-rec's.
pub const NAME_REC_K: &str = "brain-a-rec-k";
/// ARM I, starting beliefs at birth (the lead, 30 Nov): `brain-a-rec`, except that at birth the slow part's weights (both
/// copies) for three slots are set so that its guess of one reading is X times the squashed amount u of the target's
/// amount (or X times (1 - u) where the slot falls with the amount): take-in, wetness, water reading, X1; take-in,
/// hardness, reserve, falling, X2; strike, hardness, damage reading, X3. After birth nothing reads X again.
pub const NAME_REC_I: &str = "brain-a-rec-i";
/// ARM T (the lead, 30 Nov): `brain-a-rec`, except the chance of a random pick: (line 17)^2 + ED^2 x desperate + ER^2 x
/// rich, at most a half; need = the larger of the water reading (at most 1) and 1 - the reserve reading (not under 0),
/// desperate = (need - a half) / a half and rich = the reserve reading - 1, each held within 0 and 1.
pub const NAME_REC_T: &str = "brain-a-rec-t";
/// ARM W, watching (the lead, 30 Nov): `brain-a-rec`, except that for each (look of the thing, act) it counts, up to 3,
/// the acts of that kind on a thing of that look it saw another animal do and end in a change or a take-in (each watched
/// act once), and the options of that look and act get a pull W^2 x (count / 3) x the drive / (1 + n)^2, n the record's
/// own trials.
pub const NAME_REC_W: &str = "brain-a-rec-w";
/// ARM P (the lead, 30 Nov): `brain-a-rec`, except that when a new place takes the oldest place's slot, that slot's walk
/// record is cleared (as a record never met).
pub const NAME_REC_P2: &str = "brain-a-rec-pl";
/// ARM J, free belief slots (the lead, 30 Nov): `brain-a-rec`, except that at birth each of three slots (act, amount,
/// reading, size; places 69 to 80) with a size other than 0 sets the slow part's starting weights as arm I does.
pub const NAME_REC_J: &str = "brain-a-rec-j";
/// ARM F (the lead, 30 Nov, night): `brain-a-rec`, except for the four kinds of option with no thing as target (rest, move
/// on, a walk to a remembered place, a walk to an unmet block). Each kind keeps a pooled record of the five readings over
/// every act of the kind (never cut back); such an option's guess is its own record at n/(n+KB), of what is left the
/// pooled record at N/(N+KB), the rest the slow part. Each kind's pooled record also keeps the mean change of the reserve
/// and water readings over the 30 minutes after an act of the kind ends, and the option is credited with place 55's
/// weight x [what follows this kind - what follows rest], valued as its own outcome is, over (its minutes + 30).
pub const NAME_REC_F: &str = "brain-a-rec-f";
/// THE CANDIDATE (the lead, 1 Dec): `brain-a-rec` with arm I's starting beliefs (places 63, 64 and 67; the lists set
/// only X1, the water belief) and arm P's cleared place record. No other arm.
pub const NAME_REC_C: &str = "brain-a-rec-c";
/// Which of the names: 0 brain-a, 1 brain-a-pf, 2 brain-a-pvf, 3 brain-a-n, 4 brain-a-rec, 5 brain-a-rec-m, 6
/// brain-a-rec-p, 7 brain-a-rec-mp, 8 brain-a-rec-s, 9 brain-a-rec-k. With no learning freeze the first four are one
/// brain.
fn way_of(name: &str) -> Option<u8> {
    match name {
        NAME => Some(0),
        NAME_PF => Some(1),
        NAME_PVF => Some(2),
        NAME_N => Some(3),
        NAME_REC => Some(4),
        NAME_REC_M => Some(5),
        NAME_REC_P => Some(6),
        NAME_REC_MP => Some(7),
        NAME_REC_S => Some(8),
        NAME_REC_K => Some(9),
        NAME_REC_I => Some(10),
        NAME_REC_T => Some(11),
        NAME_REC_W => Some(12),
        NAME_REC_P2 => Some(13),
        NAME_REC_J => Some(14),
        NAME_REC_F => Some(15),
        NAME_REC_C => Some(16),
        _ => None,
    }
}

// ---------- sizes ----------

/// act numbers (docs/CONTRACT.md 1f: up to 15)
const NA: usize = 16;
/// bumps of copy 0 per amount; copy 1 has K + 1, shifted half a spacing
const K: usize = 8;
/// slots per amount: K + 1 bumps and one for "unknown"
const NS: usize = K + 2;
const SLOT_UNKNOWN: usize = K + 1;
/// target amounts: reach gap, length, width, hardness, weight, edge, end area, wet, still, distance
const NT: usize = 10;
/// held amounts: length, width, hardness, weight, edge, end area (scales shared with the target's 1..7)
const NH: usize = 6;
/// part amounts: length, strength
const NPA: usize = 2;
/// body amounts: reserve, water, damage, tiredness, fullness, light, day length, temperature, intake trace, damage trace;
/// and what the last decision offered: the largest water gain and the largest reserve gain guessed among its options
/// (so what follows a rest, say, is learned apart for where a drink is at hand and where none is)
const NB: usize = 12;
/// place amounts: distance, water got there, energy got there
const NPL: usize = 3;
const F_T: usize = 0;
const F_H: usize = F_T + NT * NS;
const F_HNONE: usize = F_H + NH * NS;
const F_P: usize = F_HNONE + 1;
const F_LINED: usize = F_P + NPA * NS;
const F_B: usize = F_LINED + 2;
/// each body amount also as one straight-line slot (its squashed value), so what is learned at one level carries to others
const F_LIN: usize = F_B + NB * NS;
const F_PL: usize = F_LIN + NB;
const F_BIAS: usize = F_PL + NPL * NS;
const NF: usize = F_BIAS + 1;
/// most active slots of one copy for one option
const MAXF: usize = 2 * (NT + NH + NPA + NB + NPL) + NB + 4;
/// outputs: 8 of the next outcome, then 4 learned by temporal difference
const O_RES: usize = 0;
const O_WAT: usize = 1;
const O_DMG: usize = 2;
const O_TIRED: usize = 3;
const O_COLD: usize = 4;
const O_CHANGED: usize = 5;
const O_SHARE: usize = 6;
const O_HELD: usize = 7;
const NI: usize = 8;
const O_FRES: usize = 8;
const O_FWAT: usize = 9;
const O_FDMG: usize = 10;
const O_FNOV: usize = 11;
const NO: usize = 12;
/// fast memory entries, places, moments per half of the store, replays a decision
const NMEM: usize = 256;

/// Arm M (`judge --forget fewest|oldest --mem N --records-out FILE`): which record leaves a full memory (false: the fewest
/// uses, today's rule; true: the longest untouched), how many records the memory holds, and whether the different records
/// made are counted for the side file. None: today's brain (fewest, 256, not counted). Set by the judge around a run.
pub static MEM_RULE: std::sync::Mutex<Option<(bool, usize, bool)>> = std::sync::Mutex::new(None);
/// Arm P (`judge --pick-harm H`, a marked constant for the trial, not an inborn place): a random pick draws only among the
/// valued options whose blended guess of the act's damage (`Pred::blend[O_DMG]`, the damage reading's units for the whole
/// act, before the widening) is at or below H; with none kept the decision takes the highest sum as if the draw had said
/// no. None: today's draw over every valued option. Set by the judge around a run.
pub static PICK_HARM: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);
const NPLACE: usize = 32;
const NSTORE: usize = 128;
const NREPLAY: usize = 4;

// ---------- the inborn list ----------

pub const I_A_RES: usize = 0;
pub const I_A_WAT: usize = 1;
pub const I_A_DMG: usize = 2;
/// tiredness weight = this^4
pub const I_A_TIRED: usize = 3;
/// cold weight = this^2
pub const I_A_COLD: usize = 4;
pub const I_L_WAT: usize = 5;
pub const I_L_DMG: usize = 6;
/// value units per reading unit = this^4
pub const I_S_ROOT: usize = 7;
/// horizon in minutes = this^2
pub const I_H_ROOT: usize = 8;
pub const I_ALPHA: usize = 9;
pub const I_KB: usize = 10;
pub const I_KAPPA: usize = 11;
pub const I_C0: usize = 12;
/// the fast part's lowest rate = 1 / this^2
pub const I_FLOOR_ROOT: usize = 13;
pub const I_BETA: usize = 14;
pub const I_V_CHANGED: usize = 15;
/// chance of a random option = this^2
pub const I_EPS_ROOT: usize = 16;
pub const I_DIS: usize = 17;
/// trunk length in metres (row lengths are over it)
pub const I_TRUNK: usize = 18;
/// reach beyond a part's length, metres
pub const I_R_EXTRA: usize = 19;
/// minutes in a day = DAY_A^3 x DAY_B
pub const I_DAY_A: usize = 20;
pub const I_DAY_B: usize = 21;
pub const I_W_PLACE: usize = 22;
/// square roots of the target amounts' scales, in the order of the target amounts
pub const I_SCALE_T: usize = 23;
/// square roots of the part amounts' scales
pub const I_SCALE_P: usize = I_SCALE_T + NT;
/// square roots of the body amounts' scales
pub const I_SCALE_B: usize = I_SCALE_P + NPA;
/// square roots of the place amounts' scales
pub const I_SCALE_PL: usize = I_SCALE_B + NB;
/// the intake trace's time in minutes = this^2
pub const I_T_HOUR: usize = I_SCALE_PL + NPL;
/// optimism: an option or a block not yet met is worth OPT x the drive / (1 + n)^2, where the drive is the largest of
/// A x S x G / (distance to the line) over reserve and water, G being the largest gain of each the body can take at once
pub const I_OPT: usize = I_T_HOUR + 1;
pub const I_G_RES: usize = I_OPT + 1;
pub const I_G_WAT: usize = I_G_RES + 1;
/// the weight of what is learned to follow an act, in its value
pub const I_A_F: usize = I_G_WAT + 1;
/// water owed under which water counts for less: its weight is multiplied by min(1, owed / X0_W)
pub const I_X0_W: usize = I_A_F + 1;
/// how many blocks out the walks to unmet blocks aim (0: none offered)
pub const I_FRONT: usize = I_X0_W + 1;
/// the weight of the water a remembered place promises (0: valued by the guess alone)
pub const I_A_PROM: usize = I_FRONT + 1;
/// 1: options compared by value per minute of the act; 0: by value per act
pub const I_V_RATE: usize = I_A_PROM + 1;
/// the weight of the take-in an approach makes possible (0: an approach is valued by its walk alone)
pub const I_A_LOOK: usize = I_V_RATE + 1;
/// the weight of the energy a remembered place promises
pub const I_A_PROM_E: usize = I_A_LOOK + 1;
/// the weight of what an act was seen to make takeable (0: an act is valued by its own outcome alone)
pub const I_A_MAKE: usize = I_A_PROM_E + 1;
pub const N_INBORN: usize = I_A_MAKE + 1;
/// ARM I only (`brain-a-rec-i`): the starting beliefs X1 (take-in, the thing's wetness, the water reading, rising with
/// the amount), X2 (take-in, the thing's hardness, the reserve, falling with the amount), X3 (strike, the thing's hardness,
/// the damage reading, rising with the amount); places 63, 67 and 64 of the list (67 past the judge's cap of 64; the
/// coordinator's ruling, 30 Nov)
pub const I_X1: usize = 62;
pub const I_X2: usize = 66;
pub const I_X3: usize = 63;
/// ARM T only (`brain-a-rec-t`): the weights of the desperate and the rich chance of a random pick (squared); places 65
/// and 66 of the list, past the judge's cap of 64
pub const I_ED: usize = 64;
pub const I_ER: usize = 65;
/// ARM W only (`brain-a-rec-w`): the weight of what was watched (squared); place 68, past the judge's cap
pub const I_W: usize = 67;
/// ARM J only (`brain-a-rec-j`): three belief slots of four numbers (act, amount, reading, size), places 69 to 80, past
/// the judge's cap
pub const I_J: usize = 68;
pub const NJ: usize = 3;
/// ARM J: the ranges an index number is wrapped over: the acts that can be aimed at a thing (approach to release, 0 to 8),
/// the target thing's amounts (`NT`), the readings reserve, water and damage
pub const J_ACTS: usize = 9;
pub const J_READS: usize = 3;
/// acts remembered with what they made takeable, and the looks remembered per act
const NMAKE: usize = 256;
const NMO: usize = 3;
/// blocks remembered as visited
const NVISIT: usize = 1024;
/// the part number marking a walk to a block not yet visited
const PART_FRONTIER: u8 = u8::MAX - 1;

// ---------- the acts and places of the contract (docs/CONTRACT.md 1b to 1f) ----------

const ACT_TAKEIN: u8 = 7;
const ACT_GOTO: u8 = 9;
const R_RES: usize = 0;
const R_WAT: usize = 1;
const R_DMG: usize = 2;
const R_TIRED: usize = 3;
const R_COLD: usize = 4;
const R_FULL: usize = 5;
const IN_LIGHT: usize = 0;
const IN_DAYLEN: usize = 1;
const IN_TEMP: usize = 2;
const IN_EAST: usize = 7;
const IN_SOUTH: usize = 8;
const P_LEN: usize = 0;
const P_DIST: usize = 1;
const P_HEIGHT: usize = 4;
const P_STILL: usize = 5;
const P_COLOUR: usize = 6;
const P_SMELL: usize = 7;
const P_HARD: usize = 8;
const P_WET: usize = 9;
const P_WIDTH: usize = 10;
const P_WEIGHT: usize = 11;
const P_EDGE: usize = 12;
const P_END: usize = 13;
/// a look for "no target" and "a place"
const LOOK_NONE: u32 = u32::MAX;
const LOOK_PLACE: u32 = u32::MAX - 1;
const PART_NONE: u8 = u8::MAX;

// ---------- tallies (diagnosis only) ----------

/// per block of five days b: T_BLOCK + 100 b + k
pub const T_BLOCK: u32 = 10_000;
pub const TK_TAKEIN: u32 = 0;
pub const TK_NOTHING: u32 = 1;
pub const TK_MEAL: u32 = 2;
pub const TK_ERR_BLEND: u32 = 3;
pub const TK_ERR_FAST: u32 = 4;
pub const TK_N_FAST: u32 = 5;
pub const TK_ERR_BLEND_FAST: u32 = 6;
pub const TK_FIRST: u32 = 7;
pub const TK_ERR_FIRST_SLOW: u32 = 8;
pub const TK_ERR_FIRST_MEAN: u32 = 9;
pub const TK_DECISIONS: u32 = 10;
pub const TK_DRINK: u32 = 11;
pub const TK_HARM: u32 = 12;
pub const TK_GOTO: u32 = 13;
pub const TK_MOVEON: u32 = 14;
pub const TK_REST: u32 = 15;
pub const TK_RANDOM: u32 = 16;
pub const TK_FRONTIER: u32 = 17;
pub const TK_APPROACH: u32 = 18;
/// millilitres drunk, kJ taken in
pub const TK_ML: u32 = 19;
pub const TK_KJ: u32 = 20;
/// minutes moving (approach, retreat, move on, go to), and the water reading x 1000 summed over decisions
pub const TK_MOVE_MIN: u32 = 21;
pub const TK_WATER_SUM: u32 = 22;
/// decisions with the water reading over a half; of them with a place promising water offered; of those, a walk to
/// the best such place chosen; summed shortfall of that place's value under the chosen one's; its value; its distance x 10
pub const TK_THIRSTY: u32 = 23;
pub const TK_THIRSTY_WPLACE: u32 = 24;
pub const TK_THIRSTY_WENT: u32 = 25;
pub const TK_THIRSTY_GAP: u32 = 26;
pub const TK_THIRSTY_WVAL: u32 = 27;
pub const TK_THIRSTY_WDIST: u32 = 28;
/// when not walking there: what was chosen, and the chosen value's parts (guess, negative guess, optimism, promise)
pub const TK_TH_FRONTIER: u32 = 29;
pub const TK_TH_PLACE: u32 = 30;
pub const TK_TH_APPROACH: u32 = 31;
pub const TK_TH_TAKEIN: u32 = 32;
pub const TK_TH_OTHER: u32 = 33;
pub const TK_TH_V0: u32 = 34;
pub const TK_TH_V0NEG: u32 = 35;
pub const TK_TH_OPT: u32 = 36;
pub const TK_TH_PROM: u32 = 37;
/// walks to places: promising water, else; their distance x 10; their promise; their value per minute
pub const TK_GO_WATER: u32 = 38;
pub const TK_GO_FOOD: u32 = 39;
pub const TK_GO_DIST: u32 = 40;
pub const TK_GO_PROM: u32 = 41;
pub const TK_GO_V: u32 = 42;
pub const TK_GO_OPT: u32 = 43;
pub const TK_GO_RES: u32 = 44;
pub const TK_GO_WAT: u32 = 45;
pub const TK_GO_BONUS: u32 = 46;
/// ARM K only: repeats taken in a stretch; stretches ended; their decisions summed (the pick and its repeats)
pub const TK_REPEAT: u32 = 47;
pub const TK_STRETCH_N: u32 = 48;
pub const TK_STRETCH_SUM: u32 = 49;
/// first drink on day d: T_FIRST_DRINK + d (one per animal)
pub const T_FIRST_DRINK: u32 = 1_000;
/// animals that acted on day d, and that drank on day d
pub const T_ALIVE_DAY: u32 = 2_000;
pub const T_DRANK_DAY: u32 = 3_000;

// ---------- what an option is made of ----------

#[derive(Clone, Copy)]
struct Raw {
    act: u8,
    part: u8,
    plen: f64,
    pmover: f64,
    plined: bool,
    holds: bool,
    h: [f64; NH],
    hlook: u32,
    has_t: bool,
    /// target amounts, with `tk` saying which are known
    t: [f64; NT],
    tk: u16,
    tlook: u32,
    b: [f64; NB],
    is_place: bool,
    pl: [f64; NPL],
    /// this animal's token for the target (0: none)
    tok: u64,
}

/// What one act (by its act, part, held look and target look) was seen to make takeable: the looks of things that a
/// take-in could reach after it and not before, each with how often, and the amounts last seen on it.
#[derive(Clone)]
struct Make {
    act: u8,
    part: u8,
    hlook: u32,
    tlook: u32,
    tries: f64,
    outs: Vec<(u32, f64, [f64; NT], u16)>,
}

impl Raw {
    fn empty() -> Raw {
        Raw { act: 0, part: PART_NONE, plen: 0.0, pmover: 0.0, plined: false, holds: false, h: [0.0; NH], hlook: LOOK_NONE, has_t: false, t: [0.0; NT], tk: 0, tlook: LOOK_NONE, b: [0.0; NB], is_place: false, pl: [0.0; NPL], tok: 0 }
    }
    fn reach_bit(&self) -> u128 {
        if self.has_t && self.part != PART_NONE && self.t[0] > 0.0 {
            1
        } else {
            0
        }
    }
    fn key(&self) -> u128 {
        ((self.tlook as u128) << 64) | ((self.hlook as u128) << 32) | ((self.act as u128) << 16) | ((self.part as u128) << 8) | self.reach_bit()
    }
    fn put(&self, v: &mut Vec<u8>) {
        v.push(self.act);
        v.push(self.part);
        put_f(v, self.plen);
        put_f(v, self.pmover);
        v.push(self.plined as u8);
        v.push(self.holds as u8);
        for x in self.h.iter() {
            put_f(v, *x);
        }
        put_u(v, self.hlook as u64);
        v.push(self.has_t as u8);
        for x in self.t.iter() {
            put_f(v, *x);
        }
        put_u(v, self.tk as u64);
        put_u(v, self.tlook as u64);
        for x in self.b.iter() {
            put_f(v, *x);
        }
        v.push(self.is_place as u8);
        for x in self.pl.iter() {
            put_f(v, *x);
        }
        put_u(v, self.tok);
    }
    fn get(r: &mut Rd) -> Raw {
        let mut x = Raw::empty();
        x.act = r.b();
        x.part = r.b();
        x.plen = r.f();
        x.pmover = r.f();
        x.plined = r.b() == 1;
        x.holds = r.b() == 1;
        for i in 0..NH {
            x.h[i] = r.f();
        }
        x.hlook = r.u() as u32;
        x.has_t = r.b() == 1;
        for i in 0..NT {
            x.t[i] = r.f();
        }
        x.tk = r.u() as u16;
        x.tlook = r.u() as u32;
        for i in 0..NB {
            x.b[i] = r.f();
        }
        x.is_place = r.b() == 1;
        for i in 0..NPL {
            x.pl[i] = r.f();
        }
        x.tok = r.u();
        x
    }
}

#[derive(Clone, Copy)]
struct Mem {
    key: u128,
    n: f64,
    mean: [f64; NO],
    dev: [f64; 3],
    /// for each of reserve, water and damage: the running mean and spread of the level of the store that change fills
    /// (fullness, water, damage), and for the next and the later change of each, how the residual moves with that level
    mx: [f64; 3],
    cxx: [f64; 3],
    cxy: [f64; 6],
    stamp: u64,
    /// arm M (`--forget oldest`): the brain's minute (minutes since birth) when this record was last touched (read for a
    /// guess at a decision with its act on offer, or learned from) and when it was made; not saved
    touched: f64,
    born: f64,
}

impl Mem {
    fn new(key: u128, stamp: u64) -> Mem {
        Mem { key, n: 0.0, mean: [0.0; NO], dev: [0.0; 3], mx: [0.0; 3], cxx: [0.0; 3], cxy: [0.0; 6], stamp, touched: 0.0, born: 0.0 }
    }
    /// The residual of output j at store levels `lv`: the mean, plus the slope times how far the level is from its mean.
    fn resid(&self, j: usize, lv: &[f64; 3]) -> f64 {
        let (c, k) = if j < 3 {
            (j, j)
        } else if (O_FRES..=O_FDMG).contains(&j) {
            (j - O_FRES, 3 + j - O_FRES)
        } else {
            return self.mean[j];
        };
        if self.n < 2.0 {
            return self.mean[j];
        }
        // a change follows the level of its store at most one for one
        let slope = (self.cxy[k] / (self.cxx[c] + guard())).max(-1.0).min(1.0);
        self.mean[j] + slope * (lv[c] - self.mx[c])
    }
}

/// The levels of the stores the three changes fill: fullness for reserve, water for water, damage for damage.
fn levels(b: &[f64; NB]) -> [f64; 3] {
    [b[4], b[1], b[2]]
}

#[derive(Clone, Copy)]
struct Place {
    e: f64,
    s: f64,
    wat: f64,
    en: f64,
    n: f64,
    stamp: u64,
    /// MEASURING only (read by no choice, not saved): the minute (`clock`) it was last stood at, within half a block
    seen: f64,
    /// MEASURING only (not saved): a number of its own, so the record of what followed a walk there stays with this place
    pid: u64,
}

#[derive(Clone, Copy)]
struct Moment {
    opt: Raw,
    y: [f64; NI],
    share_known: bool,
    has_next: bool,
    next: Raw,
    minutes: f64,
}

/// What was guessed for the option chosen, kept for the error counts.
#[derive(Clone, Copy, Default)]
struct Guess {
    blend_res: f64,
    slow_res: f64,
    fast_res: f64,
    fast_n: f64,
}

/// The guess for one option.
#[derive(Clone, Copy)]
struct Pred {
    blend: [f64; NO],
    slow: [f64; NO],
    /// half the copies' difference, per output
    spread: [f64; NO],
    /// the fast part's count, and the slow part's share of the mix KB / (n + KB)
    n: f64,
    trust_slow: f64,
    fast: [f64; NO],
    /// the count the pull to try what is new reads: `n`, except under brain-a-n once frozen (`nov_n`)
    nn: f64,
}

/// TWIN CHECK only (the lead, 1 Dec; measuring, read by no choice, not saved): a second brain of the same name riding in
/// this one as a shadow (`--twin-inborn FILE`). At every decision it is given the same senses, outcome and draws, values
/// its options with its own list, is told the option this brain chose and takes it, and learns through the same code. Its
/// guesses reach nothing in the world. The book keeps, per record key of an offered option, the gap between the two
/// brains' guesses of the act's own reserve, water and damage change (this brain's less the shadow's).
struct Twin {
    b: BrainA,
    /// per key: gap at birth (the first decision it is on offer), gap at its last offer, learnings of it so far (calls of
    /// `learn_fast_next` in this brain), whether it differed at birth by more than one millionth in any reading
    book: std::collections::BTreeMap<u128, ([f64; 3], [f64; 3], u32, bool)>,
    /// lines for the world to print: (the option index for a birth, the text)
    out: Vec<(Option<usize>, String)>,
    /// counts: offered options compared, of them with a gap other than exactly 0, options whose keys differ between the
    /// brains, keys born, of them differing at birth, decisions where the shadow could not take the chosen option
    offers: u64,
    nonzero: u64,
    key_miss: u64,
    born: u64,
    born_diff: u64,
    follow_miss: u64,
}

impl Twin {
    /// After both brains have decided: book the gap of each offered option's key (the first option with that key).
    fn book_decision(&mut self, dm: &Measured) {
        let sm = &self.b.meas;
        let before = (self.offers / 1000, self.nonzero, self.key_miss);
        let mut seen: Vec<u128> = vec![];
        for i in 0..dm.n_off {
            let k = dm.raws[i].key();
            if i >= sm.n_off || sm.raws[i].key() != k {
                self.key_miss += 1;
                continue;
            }
            if seen.contains(&k) {
                continue;
            }
            seen.push(k);
            self.offers += 1;
            let (p, q) = (&dm.preds[i], &sm.preds[i]);
            let g = [p.blend[O_RES] - q.blend[O_RES], p.blend[O_WAT] - q.blend[O_WAT], p.blend[O_DMG] - q.blend[O_DMG]];
            if g.iter().any(|x| *x != 0.0) {
                self.nonzero += 1;
            }
            match self.book.get_mut(&k) {
                Some(e) => e.1 = g,
                None => {
                    let diff = g.iter().any(|x| x.abs() > 1e-6);
                    self.born += 1;
                    if diff {
                        self.born_diff += 1;
                        self.out.push((Some(i), format!("TWIN_BIRTH\t{:032x}\t{}\t{:.9}\t{:.9}\t{:.9}", k, dm.raws[i].act, g[0], g[1], g[2])));
                    }
                    self.book.insert(k, (g, g, 0, diff));
                }
            }
        }
        let fm = self.b.forced_miss;
        let changed = fm != self.follow_miss;
        self.follow_miss = fm;
        // a summary when the shadow failed to follow, every 1000 offers, and at the first new nonzero gap or key miss of
        // each 200
        let nz_new = self.nonzero != before.1 && (before.1 == 0 || self.nonzero / 200 != before.1 / 200);
        let km_new = self.key_miss != before.2 && (before.2 == 0 || self.key_miss / 200 != before.2 / 200);
        if changed || self.offers / 1000 != before.0 || nz_new || km_new {
            self.out.push((None, self.sum_line()));
        }
    }

    fn sum_line(&self) -> String {
        format!("TWIN_SUM\t{}\t{}\t{}\t{}\t{}\t{}", self.offers, self.nonzero, self.key_miss, self.born, self.born_diff, self.follow_miss)
    }

    /// The driving brain has just learned this key (`learn_fast_next`): the gap at its last offer is the gap just before.
    fn learned(&mut self, key: u128) {
        if let Some(e) = self.book.get_mut(&key) {
            e.2 += 1;
            if e.3 && [1, 2, 3, 5, 10, 20].contains(&e.2) {
                self.out.push((None, format!("TWIN_GAP\t{:032x}\t{}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}\t{:.9}", key, e.2, e.1[0], e.1[1], e.1[2], e.0[0], e.0[1], e.0[2])));
            }
        }
    }
}

pub struct BrainA {
    /// TWIN CHECK only (see `Twin`): the shadow riding in this brain, if any
    twin: Option<Box<Twin>>,
    /// TWIN CHECK only: in a shadow, the option it is told to take at this decision; and the times it could not
    forced: Option<Which>,
    forced_miss: u64,
    inb: Vec<f64>,
    learning: bool,
    /// learning frozen by `freeze_learning`: what was learned of what acts do and are worth stays as it is; what is
    /// perceived where goes on being written (docs/research/27-agent-a-log.md, step 2 of the restart)
    frozen: bool,
    /// which name it was made under (`way_of`): what the learning freeze stops besides what was learned
    way: u8,
    /// weights: ((act x 2 + copy) x NF + slot) x NO + output
    w: Vec<f64>,
    mem: Vec<Mem>,
    places: Vec<Place>,
    /// blocks met (east, south from birth, whole blocks), sorted, each with how often it was met
    visited: Vec<(i32, i32, f64)>,
    store: [Vec<Moment>; 2],
    store_next: [usize; 2],
    /// the half and place of the moment last put in the store, waiting for its next option
    pending: Option<(usize, usize)>,
    prev: Option<Raw>,
    prev_guess: Guess,
    /// the largest water gain and reserve gain guessed among the last decision's options
    ctx: [f64; 2],
    /// the mean minutes each act took (1 until met); options are compared by value per minute
    act_min: [f64; NA],
    act_n: [f64; NA],
    /// minutes since birth (the sum of the minutes each act took)
    clock: f64,
    decisions: u64,
    trace_eat: f64,
    trace_dmg: f64,
    /// running mean of the reserve change of every take-in (the plain mean the slow part is read against)
    plain_mean: f64,
    plain_n: f64,
    drank: bool,
    /// the last day it decided and the last day it drank (for the counts by day)
    day_alive: f64,
    day_drank: f64,
    /// the longest bare reach seen among the parts that can move, metres (0 until seen)
    bare_max: f64,
    /// the block the last walk to an unmet block aimed at; it counts as met when the walk ends, reached or not
    aim: Option<(i32, i32)>,
    /// the part that takes in (index, length, strength), once offered
    taker: Option<(u8, f64, f64)>,
    /// what acts were seen to make takeable
    makes: Vec<Make>,
    /// the tokens a take-in could reach at the last decision
    takeable: Vec<u64>,
    /// BUILD PRINT only: tokens lately made takeable by an act (read by nothing but the prints)
    made: Vec<u64>,
    /// BUILD PRINT only: today's counts and the minute of the first drink
    dcount: [f64; 12],
    first_drink_min: f64,
    /// BUILD PRINT only: a label telling this animal's prints apart, from a pure hash of its draws; read by nothing else
    bid: f64,
    tallies: Vec<(u32, u64)>,
    /// for `explain` only (not saved, read by no choice): each offered option of the last decision, its total, its parts
    /// (`WHY_NAMES`, per minute as the total is), the fast part's count and where the guess came from
    why: Vec<(f64, [f64; NWHY], f64, u8)>,
    /// MEASURING only (the lead's measurements 1 and 3, 30 Nov; read by no choice): what the last decision kept so that
    /// `explain` can give its named numbers beside the parts, per offered option (`measure_terms`)
    meas: Measured,
    /// MEASURING only: the last outcome's change of the damage and cold readings and its minutes
    last_out: Option<(f64, f64, f64)>,
    /// brain-a-n only, once frozen: how often each act (by its key) has been done, counted on from the fast memory's
    /// count at the freeze; read only by the pull to try what is new
    nov: Vec<(u128, f64)>,
    /// MEASURING only (the remedy round's step 0; read by no choice, not saved): per key, a shadow of the plain record:
    /// the number of acts done with the outcome seen, and the plain mean of the change of reserve, water and damage they
    /// brought (every trial weighed alike, never cut back)
    shadow: Vec<(u128, f64, [f64; 3])>,
    /// MEASURING only (read by no choice, not saved): at the last learning of the fast memory, whether its count was cut
    /// back, and which readings' misses passed the bar (reserve, water, damage)
    last_cut: Option<[bool; 3]>,
    /// arm M: the longest untouched record leaves a full memory (else the fewest uses), the memory's size, and whether the
    /// different records made are counted (the plain record's keys, `shadow`, at the brain's minutes 40 and 80 days)
    forget_oldest: bool,
    nmem: usize,
    count_records: bool,
    /// arm P: the bar on the blended damage guess for a random pick (None: off)
    pick_harm: Option<f64>,
    made_at: [Option<usize>; 2],
    /// MEASURING only: the widest target (row width over trunk length) of a take-in that brought energy so far
    wmax_paid: f64,
    /// SHADOW, measuring only (the second remedy's step 0; read by no choice, not saved): the record of what followed each
    /// act, per slot (`fkey`) in four cells (light reading above a half or not, fullness reading above a half or not, both
    /// at the decision): trials and the plain mean of the discounted change of reserve, water and damage over the horizon
    /// after the act ended, from the readings handed back (`follow_add`)
    follow: Vec<(u128, [(f64, [f64; 3]); 4])>,
    /// SHADOW: the windows still open: slot, cell, the minute (`clock`) the act ended, the sums so far, the act's code for
    /// the build print
    follow_open: Vec<(u128, usize, f64, [f64; 3], u8)>,
    /// the number the next new place takes (measuring only)
    pid_next: u64,
    /// SHADOW, measuring only (the record on one clock; read by no choice, not saved): per slot (`fkey`) and cell
    /// (`fcell`), trials and the plain mean of the change of the five priced readings (reserve, water, damage, tiredness,
    /// cold) from the decision to floor(h) minutes after it, minute k from the decision weighted gamma^k, the act's own
    /// minutes inside
    clock_rec: Vec<(u128, [(f64, [f64; 5]); 4])>,
    /// SHADOW: its open windows: slot, cell, the decision's minute (`clock`), sums so far, the act's code for the print
    clock_open: Vec<(u128, usize, f64, [f64; 5], u8)>,
    /// SHADOW: the animal's own mean over all acts per cell (its average hour there)
    clock_all: [(f64, [f64; 5]); 4],
    /// ARM K only (`brain-a-rec-k`, not saved): the stretch running after a random pick: the picked option's memory key,
    /// the repeats still allowed, and the decisions in the stretch so far (the pick and its repeats)
    stretch: Option<(u128, u32, u32)>,
    /// ARM W only (`brain-a-rec-w`, not saved): for each (look of the thing, act), the times another animal was seen to do
    /// that act on such a thing and change it or take it in, at most 3
    w_seen: Vec<(u32, u8, f64)>,
    /// ARM W only: for each perceived animal (the watcher's token for it), the minute its last watched act began and
    /// whether that act is counted
    w_track: Vec<(u64, f64, bool)>,
    /// ARM W only (measuring): the watched acts counted over the life, not capped (print term `w_n`)
    w_n: u32,
    /// SPEED only (not saved, read by no choice): bumped at every change of the slow part's weights `w` or of the inborn
    /// list, so that the two caches below are never read across such a change
    w_gen: u64,
    /// ARM F only (`brain-a-rec-f`, not saved): per kind (0 rest, 1 move on, 2 walk to a remembered place, 3 walk to an
    /// unmet block) the pooled record: its count, the means of the five readings' changes, the count of closed
    /// 30-minute windows and the means of the reserve and water readings' changes over them
    f_pool: [(f64, [f64; 5], f64, [f64; 2]); 4],
    /// ARM F only: the open windows: kind, the minute the act ended, the changes of reserve and water so far
    f_open: Vec<(usize, f64, [f64; 2])>,
    /// SPEED only: the body block of `features` for the last body asked for (every option of one decision shares it)
    body_cache: std::cell::RefCell<BodyCache>,
    /// SPEED only: per act and copy, the slow part's sum over the body block alone, for options with no slot before it
    /// (walks to places and blocks): the same products added in the same order as `slow` adds them
    pre_cache: std::cell::RefCell<Vec<PreCache>>,
}

/// MEASURING only (read by no choice, not saved): what one decision kept for `explain`: every option valued (offered
/// options first), its guess, total and the parts of its total, the body and place, the pick and how it was made, and per
/// offered option the arm W numbers, the divisor of its parts and the rest's two guesses taken at the decision.
#[derive(Default)]
struct Measured {
    raws: Vec<Raw>,
    preds: Vec<Pred>,
    vals: Vec<f64>,
    split: Vec<(f64, f64, f64)>,
    body: [f64; NB],
    here: (f64, f64),
    n_off: usize,
    pick: usize,
    rule: u8,
    best: f64,
    pick_mark: f64,
    desperate: f64,
    rich: f64,
    chance: f64,
    opts: Vec<(f64, f64, f64, Option<(f64, [f64; NB], f64, f64)>)>,
    /// arm P, MEASURING only: whether the draw said pick with the bar on (1) or not (0); at such a draw the options kept,
    /// and the options dropped by act (index = act)
    pp_draw: f64,
    pp_kept: f64,
    pp_drop: [f64; NA],
}

/// SPEED only: the body block of the features: per copy the slots and weights, in the order `features` pushes them.
struct BodyCache {
    valid: bool,
    gen: u64,
    key: [u64; NB],
    f: [[(usize, f64); 3 * NB]; 2],
    n: [usize; 2],
}

/// SPEED only: one act and copy's slow-part sum over the body block alone.
#[derive(Clone, Copy)]
struct PreCache {
    valid: bool,
    gen: u64,
    key: [u64; NB],
    y: [f64; NO],
}

/// ARM K: the longest stretch a random pick may start (the pick and its repeats). MARKED CONSTANT (the lead: 8).
const LMAX: u32 = 8;
/// ARM F: the window after an act ends, in minutes (the author's)
const F_WIN: f64 = 30.0;
/// ARM K: draw places of the brain's own stream that no other name uses
const DRAW_STRETCH: u64 = 21;
const DRAW_STRETCH_TIE: u64 = 22;

/// The parts of an option's value as `explain` names them: the guessed change of reserve, water and damage weighed by the
/// drive, tiredness, cold, changing the thing, novelty, the learned future, the copies' disagreement, optimism, the
/// take-in an approach allows, the take-in of what the act was seen to make takeable.
const NWHY: usize = 12;
const WHY_NAMES: [&str; NWHY] = ["res", "wat", "dmg", "tired", "cold", "changed", "novel", "future", "disagree", "optimism", "look", "make"];

// ---------- small helpers ----------

fn put_f(v: &mut Vec<u8>, x: f64) {
    v.extend_from_slice(&x.to_le_bytes());
}
fn put_u(v: &mut Vec<u8>, x: u64) {
    v.extend_from_slice(&x.to_le_bytes());
}
struct Rd<'a> {
    b: &'a [u8],
    i: usize,
}
impl<'a> Rd<'a> {
    fn b(&mut self) -> u8 {
        let x = self.b[self.i];
        self.i += 1;
        x
    }
    fn u(&mut self) -> u64 {
        let mut a = [0u8; 8];
        a.copy_from_slice(&self.b[self.i..self.i + 8]);
        self.i += 8;
        u64::from_le_bytes(a)
    }
    fn f(&mut self) -> f64 {
        f64::from_bits(self.u())
    }
    fn u128(&mut self) -> u128 {
        let lo = self.u() as u128;
        let hi = self.u() as u128;
        (hi << 64) | lo
    }
}

/// The BRAINA_* build prints on stderr are written only when the environment variable FICKLE_TRACE is 1 (read once per
/// run). They are read by nothing in the run, so the world is the same with them on or off.
fn trace_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_TRACE").map_or(false, |v| v == "1"))
}

/// MEASURING only (H3): `explain` also speaks of the walks when FICKLE_GOTO=1.
fn goto_print_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var("FICKLE_GOTO").map_or(false, |v| v == "1"))
}

/// the one guard against dividing by nothing
fn guard() -> f64 {
    1.0 / 256.0
}

/// The whole number at or below x.
fn floor_i(x: f64) -> i32 {
    let t = x as i32;
    if (t as f64) > x {
        t - 1
    } else {
        t
    }
}

fn look_of(row: &Row24) -> u32 {
    let c = row[P_COLOUR].max(0.0).min(65535.0) as u32;
    let s = row[P_SMELL].max(0.0).min(65535.0) as u32;
    (c << 16) | s
}

/// The two copies' slots for an amount x on scale sc: (slot, weight) pairs, two per copy.
fn bumps(x: f64, sc: f64) -> [[(usize, f64); 2]; 2] {
    let z = x / sc.max(guard());
    let u = z / (1.0 + z.abs());
    let d = 2.0 / (K as f64 - 1.0);
    // copy 0: K knots from -1 to 1
    let p0 = ((u + 1.0) / d).max(0.0);
    let mut j0 = p0 as usize;
    if j0 > K - 2 {
        j0 = K - 2;
    }
    let f0 = (p0 - j0 as f64).max(0.0).min(1.0);
    // copy 1: K + 1 knots from -1 - d/2, spaced d
    let p1 = ((u + 1.0) / d + 0.5).max(0.0);
    let mut j1 = p1 as usize;
    if j1 > K - 1 {
        j1 = K - 1;
    }
    let f1 = (p1 - j1 as f64).max(0.0).min(1.0);
    [[(j0, 1.0 - f0), (j0 + 1, f0)], [(j1, 1.0 - f1), (j1 + 1, f1)]]
}

impl BrainA {
    pub fn new() -> BrainA {
        // arm M's rule, read once (a guard held across the struct below would lock the mutex against itself)
        let rule = *MEM_RULE.lock().unwrap();
        BrainA {
            inb: vec![],
            learning: true,
            frozen: false,
            way: 0,
            w: vec![0.0; NA * 2 * NF * NO],
            mem: vec![],
            places: vec![],
            visited: vec![],
            store: [vec![], vec![]],
            store_next: [0, 0],
            pending: None,
            prev: None,
            prev_guess: Guess::default(),
            ctx: [0.0, 0.0],
            act_min: [1.0; NA],
            act_n: [0.0; NA],
            clock: 0.0,
            decisions: 0,
            trace_eat: 0.0,
            trace_dmg: 0.0,
            plain_mean: 0.0,
            plain_n: 0.0,
            drank: false,
            day_alive: -1.0,
            day_drank: -1.0,
            bare_max: 0.0,
            aim: None,
            taker: None,
            makes: vec![],
            takeable: vec![],
            made: vec![],
            dcount: [0.0; 12],
            first_drink_min: -1.0,
            bid: 0.0,
            twin: None,
            forced: None,
            forced_miss: 0,
            tallies: vec![],
            why: vec![],
            meas: Measured::default(),
            last_out: None,
            nov: vec![],
            shadow: vec![],
            last_cut: None,
            forget_oldest: rule.map_or(false, |r| r.0),
            nmem: rule.map_or(NMEM, |r| r.1),
            count_records: rule.map_or(false, |r| r.2),
            pick_harm: *PICK_HARM.lock().unwrap(),
            made_at: [None, None],
            wmax_paid: 0.0,
            follow: vec![],
            follow_open: vec![],
            pid_next: 0,
            clock_rec: vec![],
            clock_open: vec![],
            clock_all: [(0.0, [0.0; 5]); 4],
            stretch: None,
            w_seen: vec![],
            w_track: vec![],
            w_n: 0,
            w_gen: 0,
            f_pool: [(0.0, [0.0; 5], 0.0, [0.0; 2]); 4],
            f_open: vec![],
            body_cache: std::cell::RefCell::new(BodyCache { valid: false, gen: 0, key: [0; NB], f: [[(0, 0.0); 3 * NB]; 2], n: [0, 0] }),
            pre_cache: std::cell::RefCell::new(vec![PreCache { valid: false, gen: 0, key: [0; NB], y: [0.0; NO] }; NA * 2]),
        }
    }

    /// The brain under one of its three names (`NAME`, `NAME_PF`, `NAME_PVF`); they differ only in what the learning
    /// freeze stops.
    pub fn named(name: &str) -> BrainA {
        let mut a = BrainA::new();
        a.way = way_of(name).unwrap_or(0);
        a
    }

    /// What is learned of what acts do and are worth may change (not stopped by either freeze).
    fn learns(&self) -> bool {
        self.learning && !self.frozen
    }
    /// The places may be written: stopped by the old freeze, and by the learning freeze under brain-a-pf and brain-a-pvf.
    fn writes_places(&self) -> bool {
        self.learning && !(self.frozen && (self.way == 1 || self.way == 2))
    }
    /// The blocks met may be written: stopped by the old freeze, and by the learning freeze under brain-a-pvf.
    fn writes_visits(&self) -> bool {
        self.learning && !(self.frozen && self.way == 2)
    }
    /// The count the pull to try what is new reads for an act of this key: the fast memory's count `n`, except under
    /// brain-a-n once frozen, where it is counted on (`nov`) from that count.
    fn nov_n(&self, key: u128, n: f64) -> f64 {
        if self.frozen && self.way == 3 {
            match self.nov.binary_search_by(|e| e.0.cmp(&key)) {
                Ok(i) => self.nov[i].1,
                Err(_) => n,
            }
        } else {
            n
        }
    }

    /// brain-a-rec: the fast memory keeps the act's own outcome, not its difference from the slow part's guess.
    fn keeps_record(&self) -> bool {
        self.way >= 4
    }

    /// DIAGNOSTIC ARMS only: the record of a take-in on a thing of this look within reach (by the part that takes in), if
    /// its record of the reserve change is above zero on at least one trial: that record's damage change.
    fn pays(&self, row: &Row24) -> Option<f64> {
        let (pi, _, _) = self.taker?;
        let key = ((look_of(row) as u128) << 64) | ((LOOK_NONE as u128) << 32) | ((ACT_TAKEIN as u128) << 16) | ((pi as u128) << 8);
        let m = &self.mem[self.find(key).ok()?];
        if m.n >= 1.0 && m.mean[O_RES] > 0.0 {
            Some(m.mean[O_DMG])
        } else {
            None
        }
    }

    /// DIAGNOSTIC ARMS only: the hand rule, after the brain has valued its options. Returns (1 move-on or 2 approach, the
    /// option index). P: fullness reading under 0.4, and a thing sensed with no take-in offered on it (farther than reach)
    /// whose take-in record pays and whose recorded damage change is at most the larger of 0 and the damage change recorded
    /// for the take-in slot that pays with the largest count: the nearest such thing (row distance, then the lowest option)
    /// is approached, when that approach is offered. M: light reading above a half, fullness under 0.1, and no thing sensed
    /// whose take-in record pays: the move-on option (the best valued, if several), when offered.
    fn hand_rule(&self, s: &Senses, body: &[f64; NB], vals: &[f64]) -> Option<(u8, usize)> {
        let p_on = self.way == 6 || self.way == 7;
        let m_on = self.way == 5 || self.way == 7;
        if p_on && body[4] < 0.4 {
            if let Some((pi, _, _)) = self.taker {
                let mut thr: Option<(f64, f64)> = None;
                for m in self.mem.iter() {
                    let act = ((m.key >> 16) & 0xff) as u8;
                    let part = ((m.key >> 8) & 0xff) as u8;
                    if act == ACT_TAKEIN && part == pi && (m.key & 1) == 0 && m.n >= 1.0 && m.mean[O_RES] > 0.0 && thr.map_or(true, |t| m.n > t.0) {
                        thr = Some((m.n, m.mean[O_DMG]));
                    }
                }
                if let Some((_, td)) = thr {
                    let lim = td.max(0.0);
                    let mut best: Option<(f64, usize)> = None;
                    for (oi, o) in s.options.iter().enumerate() {
                        if o.act != 0 {
                            continue;
                        }
                        let ti = match o.target {
                            Some(t) => t,
                            None => continue,
                        };
                        if s.options.iter().any(|q| q.act == ACT_TAKEIN && q.target == Some(ti)) {
                            continue;
                        }
                        if let Some(row) = s.things.get(ti).and_then(|t| t.row.as_ref()) {
                            if let Some(d) = self.pays(row) {
                                if d <= lim && best.map_or(true, |b| row[P_DIST] < b.0) {
                                    best = Some((row[P_DIST], oi));
                                }
                            }
                        }
                    }
                    if let Some((_, oi)) = best {
                        return Some((2, oi));
                    }
                }
            }
        }
        if m_on && body[5] > 0.5 && body[4] < 0.1 {
            let any = s.things.iter().any(|t| t.row.as_ref().map_or(false, |r| self.pays(r).is_some()));
            if !any {
                let mut best: Option<usize> = None;
                for (oi, o) in s.options.iter().enumerate() {
                    if o.act == 2 && best.map_or(true, |b| vals[oi] > vals[b]) {
                        best = Some(oi);
                    }
                }
                if let Some(oi) = best {
                    return Some((1, oi));
                }
            }
        }
        None
    }

    fn n(&self, k: usize) -> f64 {
        self.inb.get(k).copied().unwrap_or(0.0)
    }
    fn sq(&self, k: usize) -> f64 {
        let x = self.n(k);
        x * x
    }
    fn s_units(&self) -> f64 {
        let x = self.sq(I_S_ROOT);
        x * x
    }
    fn day(&self) -> f64 {
        let a = self.n(I_DAY_A);
        (a * a * a * self.n(I_DAY_B)).max(1.0)
    }

    fn tally(&mut self, code: u32, n: u64) {
        if n == 0 {
            return;
        }
        match self.tallies.binary_search_by_key(&code, |e| e.0) {
            Ok(i) => self.tallies[i].1 += n,
            Err(i) => self.tallies.insert(i, (code, n)),
        }
    }
    fn block_tally(&mut self, k: u32, n: u64) {
        let b = (self.clock / (5.0 * self.day())) as u32;
        self.tally(T_BLOCK + 100 * b.min(99) + k, n);
    }
    /// an error in reading units as a whole number for the tallies: x S^2
    fn err_units(&self, e: f64) -> u64 {
        let s = self.s_units();
        (e.abs() * s * s) as u64
    }

    /// The body amounts of this decision.
    fn body(&self, s: &Senses) -> [f64; NB] {
        let r = |k: usize| s.needs.get(k).copied().unwrap_or(0.0);
        let i = |k: usize| s.inner.get(k).copied().unwrap_or(0.0);
        [r(R_RES), r(R_WAT), r(R_DMG), r(R_TIRED), r(R_FULL), i(IN_LIGHT), i(IN_DAYLEN), i(IN_TEMP), self.trace_eat, self.trace_dmg, self.ctx[0], self.ctx[1]]
    }

    /// The raw description of an offered act.
    fn raw_option(&self, s: &Senses, oi: usize, body: &[f64; NB]) -> Raw {
        let o = &s.options[oi];
        let mut x = Raw::empty();
        x.act = o.act;
        x.b = *body;
        let mut held_len_m = 0.0;
        if let Some(p) = o.part.as_ref() {
            x.part = p.index;
            x.plen = p.len;
            x.pmover = p.mover;
            x.plined = p.lined;
            // a take-in is made with an emptied part (docs/CONTRACT.md 1f), so what it holds plays no part
            if o.act != ACT_TAKEIN {
                if let Some(h) = p.holds_row.as_ref() {
                    x.holds = true;
                    x.h = [h[P_LEN], h[P_WIDTH], h[P_HARD], h[P_WEIGHT], h[P_EDGE], h[P_END]];
                    x.hlook = look_of(h);
                    held_len_m = h[P_LEN].max(0.0) * self.n(I_TRUNK);
                }
            }
        }
        if let Some(ti) = o.target {
            if let Some(row) = s.things.get(ti).and_then(|t| t.row.as_ref()) {
                x.has_t = true;
                x.tok = s.things[ti].token;
                x.tlook = look_of(row);
                // the reach gap: how far the thing stands above what this part reaches with what it holds (for an act with
                // no part, above the longest bare reach, as the row gives it)
                let gap = if o.part.is_some() && self.bare_max > 0.0 { row[P_HEIGHT] + self.bare_max - (x.plen + self.n(I_R_EXTRA) + held_len_m) } else { row[P_HEIGHT] };
                let vals = [gap, row[P_LEN], row[P_WIDTH], row[P_HARD], row[P_WEIGHT], row[P_EDGE], row[P_END], row[P_WET], row[P_STILL], row[P_DIST]];
                let mut tk: u16 = 0;
                for (k, v) in vals.iter().enumerate() {
                    // places 3 to 6 read -1 (unknown) until this animal has met the thing
                    let known = !(k >= 3 && k <= 6 && *v < 0.0);
                    if known {
                        tk |= 1 << k;
                    }
                }
                x.t = vals;
                x.tk = tk;
            }
        }
        x
    }

    fn raw_place(&self, pi: usize, here: (f64, f64), body: &[f64; NB]) -> Raw {
        let p = &self.places[pi];
        let (de, ds) = (p.e - here.0, p.s - here.1);
        let mut x = Raw::empty();
        x.act = ACT_GOTO;
        x.part = pi as u8;
        x.tlook = LOOK_PLACE;
        x.b = *body;
        x.is_place = true;
        // the water a place promises: the share of the water owed it filled before, times what is owed now
        x.pl = [(de * de + ds * ds).sqrt(), p.wat * body[1].max(0.0), p.en];
        x
    }

    /// Active slots of each copy for an option, and how many.
    fn features(&self, x: &Raw, out: &mut [[(usize, f64); MAXF]; 2], cnt: &mut [usize; 2]) {
        self.features_split(x, out, cnt);
    }

    /// The body block of `features`: per copy, for each body amount its bumps and then its straight-line slot, zero
    /// weights left out, exactly as `features` made them before; kept for the last body asked for.
    fn body_features(&self, b: &[f64; NB], out: &mut [[(usize, f64); MAXF]; 2], cnt: &mut [usize; 2]) {
        let mut key = [0u64; NB];
        for k in 0..NB {
            key[k] = b[k].to_bits();
        }
        let mut bc = self.body_cache.borrow_mut();
        if !bc.valid || bc.gen != self.w_gen || bc.key != key {
            let mut f = [[(0usize, 0.0f64); 3 * NB]; 2];
            let mut n = [0usize; 2];
            for k in 0..NB {
                let sc = self.sq(I_SCALE_B + k);
                let bb = bumps(b[k], sc);
                for c in 0..2 {
                    for &(j, wt) in bb[c].iter() {
                        if wt != 0.0 {
                            f[c][n[c]] = (F_B + k * NS + j, wt);
                            n[c] += 1;
                        }
                    }
                }
                let z = b[k] / sc.max(guard());
                for c in 0..2 {
                    let wt = z / (1.0 + z.abs());
                    if wt != 0.0 {
                        f[c][n[c]] = (F_LIN + k, wt);
                        n[c] += 1;
                    }
                }
            }
            bc.valid = true;
            bc.gen = self.w_gen;
            bc.key = key;
            bc.f = f;
            bc.n = n;
        }
        for c in 0..2 {
            let n = bc.n[c];
            out[c][cnt[c]..cnt[c] + n].copy_from_slice(&bc.f[c][..n]);
            cnt[c] += n;
        }
    }

    /// `features`, also giving per copy the number of slots before the body block and the number up to its end.
    fn features_split(&self, x: &Raw, out: &mut [[(usize, f64); MAXF]; 2], cnt: &mut [usize; 2]) -> ([usize; 2], [usize; 2]) {
        *cnt = [0, 0];
        let push = |out: &mut [[(usize, f64); MAXF]; 2], cnt: &mut [usize; 2], c: usize, slot: usize, wt: f64| {
            if wt != 0.0 {
                out[c][cnt[c]] = (slot, wt);
                cnt[c] += 1;
            }
        };
        let amount = |out: &mut [[(usize, f64); MAXF]; 2], cnt: &mut [usize; 2], base: usize, v: Option<f64>, sc: f64| match v {
            Some(v) => {
                let bb = bumps(v, sc);
                for c in 0..2 {
                    for &(j, wt) in bb[c].iter() {
                        push(out, cnt, c, base + j, wt);
                    }
                }
            }
            None => {
                for c in 0..2 {
                    push(out, cnt, c, base + SLOT_UNKNOWN, 1.0);
                }
            }
        };
        if x.has_t {
            for k in 0..NT {
                let v = if x.tk & (1 << k) != 0 { Some(x.t[k]) } else { None };
                amount(out, cnt, F_T + k * NS, v, self.sq(I_SCALE_T + k));
            }
        }
        if x.part != PART_NONE && !x.is_place {
            if x.holds {
                for k in 0..NH {
                    amount(out, cnt, F_H + k * NS, Some(x.h[k]), self.sq(I_SCALE_T + 1 + k));
                }
            } else {
                for c in 0..2 {
                    push(out, cnt, c, F_HNONE, 1.0);
                }
            }
            amount(out, cnt, F_P, Some(x.plen), self.sq(I_SCALE_P));
            amount(out, cnt, F_P + NS, Some(x.pmover), self.sq(I_SCALE_P + 1));
            for c in 0..2 {
                push(out, cnt, c, F_LINED + if x.plined { 1 } else { 0 }, 1.0);
            }
        }
        let pre = *cnt;
        self.body_features(&x.b, out, cnt);
        let body_end = *cnt;
        if x.is_place {
            for k in 0..NPL {
                amount(out, cnt, F_PL + k * NS, Some(x.pl[k]), self.sq(I_SCALE_PL + k));
            }
        }
        for c in 0..2 {
            push(out, cnt, c, F_BIAS, 1.0);
        }
        (pre, body_end)
    }

    fn base(act: u8, c: usize) -> usize {
        ((act as usize).min(NA - 1) * 2 + c) * NF
    }

    /// Each copy's outputs for an option.
    fn slow(&self, x: &Raw, meter: &mut Meter) -> ([[f64; NO]; 2], [[(usize, f64); MAXF]; 2], [usize; 2]) {
        let mut fs = [[(0usize, 0.0f64); MAXF]; 2];
        let mut cnt = [0usize; 2];
        let (pre, body_end) = self.features_split(x, &mut fs, &mut cnt);
        let mut y = [[0.0; NO]; 2];
        let mut key = [0u64; NB];
        for k in 0..NB {
            key[k] = x.b[k].to_bits();
        }
        let act = (x.act as usize).min(NA - 1);
        for c in 0..2 {
            let b = Self::base(x.act, c);
            let mut start = 0;
            // no slot before the body block: the sum over the body block is the same for every such option of this act
            // at this body and these weights, so it is taken from the last one (the same products added in the same order)
            if pre[c] == 0 {
                let pc = self.pre_cache.borrow()[act * 2 + c];
                if pc.valid && pc.gen == self.w_gen && pc.key == key {
                    y[c] = pc.y;
                    start = body_end[c];
                }
            }
            for i in start..cnt[c] {
                if pre[c] == 0 && start == 0 && i == body_end[c] {
                    self.pre_cache.borrow_mut()[act * 2 + c] = PreCache { valid: true, gen: self.w_gen, key, y: y[c] };
                }
                let (slot, wt) = fs[c][i];
                let row = &self.w[(b + slot) * NO..(b + slot + 1) * NO];
                for j in 0..NO {
                    y[c][j] += wt * row[j];
                }
            }
            meter.add((cnt[c] * NO) as u64);
        }
        (y, fs, cnt)
    }

    fn find(&self, key: u128) -> Result<usize, usize> {
        self.mem.binary_search_by(|m| m.key.cmp(&key))
    }

    fn predict(&self, x: &Raw, meter: &mut Meter) -> Pred {
        let (y, _, _) = self.slow(x, meter);
        let mut slow = [0.0; NO];
        let mut spread = [0.0; NO];
        for j in 0..NO {
            slow[j] = 0.5 * (y[0][j] + y[1][j]);
            spread[j] = 0.5 * (y[0][j] - y[1][j]).abs();
        }
        let kb = self.n(I_KB).max(0.0);
        // the fast part keeps, per look, what the outcome was beyond the slow part's guess at the time (a residual), so the
        // slow part carries how the outcome follows the body and the fast part what is particular to this look
        let (n, resid) = match self.find(x.key()) {
            Ok(i) => {
                let m = &self.mem[i];
                let lv = levels(&x.b);
                let mut r = [0.0; NO];
                for j in 0..NO {
                    r[j] = m.resid(j, &lv);
                }
                (m.n, r)
            }
            Err(_) => (0.0, [0.0; NO]),
        };
        meter.add(8);
        let trust_slow = if n + kb > 0.0 { kb / (n + kb) } else { 1.0 };
        let mut blend = [0.0; NO];
        let mut fast = [0.0; NO];
        // brain-a-rec: for the act's own outcome (the first NI figures) the memory holds the record itself, mixed with the
        // slow part by their shares; what follows the act stays a difference from the slow part, as in brain-a
        let rec = self.keeps_record();
        for j in 0..NO {
            if rec && j < NI {
                fast[j] = resid[j];
                blend[j] = trust_slow * slow[j] + (1.0 - trust_slow) * resid[j];
            } else {
                fast[j] = slow[j] + resid[j];
                blend[j] = slow[j] + (1.0 - trust_slow) * resid[j];
            }
        }
        // ARM F only: an option with no thing as target leans, for the five readings, on its kind's pooled record before
        // the slow part: own record n/(n+KB), of the rest the pooled record N/(N+KB), the rest the slow part
        if self.way == 15 {
            if let Some(k) = Self::f_kind(x) {
                let (wo, wp, _) = self.f_weights(n, k);
                let pool = self.f_pool[k].1;
                for j in 0..5 {
                    blend[j] = wo * resid[j] + (1.0 - wo) * (wp * pool[j] + (1.0 - wp) * slow[j]);
                }
            }
        }
        let nn = self.nov_n(x.key(), n);
        Pred { blend, slow, spread, n, trust_slow, fast, nn }
    }

    /// ARM F: the kind of an option with no thing as target: 0 rest, 1 move on, 2 a walk to a remembered place, 3 a walk
    /// to an unmet block; none for every other option.
    fn f_kind(x: &Raw) -> Option<usize> {
        if x.act == ACT_GOTO && x.is_place {
            Some(if x.part == PART_FRONTIER { 3 } else { 2 })
        } else if x.has_t || x.is_place {
            None
        } else if x.act == 3 {
            Some(0)
        } else if x.act == 2 {
            Some(1)
        } else {
            None
        }
    }

    /// ARM F: the three weights of a guess: own record, pooled record, slow part (they add to 1).
    fn f_weights(&self, n: f64, k: usize) -> (f64, f64, f64) {
        let kb = self.n(I_KB).max(0.0);
        let wo = if n + kb > 0.0 { n / (n + kb) } else { 0.0 };
        let pn = self.f_pool[k].0;
        let wp = if pn + kb > 0.0 { pn / (pn + kb) } else { 0.0 };
        (wo, wp, (1.0 - wo) * (1.0 - wp))
    }

    /// ARM F: the credit of an option of kind k, a value a minute: place 55's weight x [what follows kind k - what follows
    /// rest], reserve and water valued as the act's own outcome is, over (the act's minutes + 30).
    fn f_credit(&self, k: usize, act: u8, body: &[f64; NB]) -> f64 {
        let af = self.n(I_A_F);
        if af == 0.0 {
            return 0.0;
        }
        let s = self.s_units();
        let mr = body[0].max(guard());
        let ww = self.water_w(body[1]);
        let dr = self.f_pool[k].3[0] - self.f_pool[0].3[0];
        let dw = self.f_pool[k].3[1] - self.f_pool[0].3[1];
        af * (s * self.n(I_A_RES) * dr / mr - s * ww * dw) / (self.mins(act) + F_WIN)
    }

    /// MEASURING only (opening print): an option's total as `decide` works it out, with the weight A_F set to `af` in
    /// place of place 55's: the same steps (own value and optimism over the act's minutes; an approach's look ahead to
    /// the take-in; an act's look ahead through what it was seen to make; a place's promise; arm F's credit), the same
    /// guesses (`p`; the look-aheads' guesses asked again with a meter of their own). Changes nothing.
    /// MEASURING only (F8, the opening print): the make record of an act on a thing (act, part, held look, target look)
    /// and the figure `e` the sum would weigh by A_MAKE, worked out as `decide` does whatever A_MAKE is (on its own
    /// meter, so the cost count is as before): (record found, tries, looks kept, sum of their counts, e). Read by no
    /// choice.
    fn make_meas(&self, x: &Raw, body: &[f64; NB], drive: f64) -> (bool, f64, f64, f64, f64) {
        let mut meter = Meter::default();
        let mi = match self.make_find(x.act, x.part, x.hlook, x.tlook) {
            Some(mi) => mi,
            None => return (false, 0.0, 0.0, 0.0, 0.0),
        };
        let m = &self.makes[mi];
        let csum: f64 = m.outs.iter().map(|o| o.1).sum();
        let mut e = 0.0f64;
        if let Some((pi, plen, pmover)) = self.taker {
            for &(lk, c, tt, tk) in m.outs.iter() {
                let mut h = Raw::empty();
                h.act = ACT_TAKEIN;
                h.part = pi;
                h.plen = plen;
                h.pmover = pmover;
                h.plined = true;
                h.has_t = true;
                h.tlook = lk;
                h.t = tt;
                h.t[9] = 1.0;
                h.tk = tk;
                h.b = *body;
                let ph = self.predict(&h, &mut meter);
                let (vh, _) = self.value(&ph, body, false);
                let oh = self.optimism(ph.nn, drive);
                e = e.max(c / (m.tries + 1.0) * (vh + oh));
            }
        }
        (true, m.tries, m.outs.len() as f64, csum, e)
    }

    fn total_at_af(&self, x: &Raw, p: &Pred, body: &[f64; NB], op: f64, drive: f64, in_opts: bool, af: f64) -> f64 {
        let mut meter = Meter::default();
        let (v0, _, _) = self.value_terms_af(p, body, x.is_place, af);
        let mut v = (v0 + op) / self.mins(x.act);
        let a_look = self.n(I_A_LOOK);
        if x.act == 0 && x.has_t && a_look > 0.0 {
            if let Some((pi, plen, pmover)) = self.taker {
                let mut h = *x;
                h.act = ACT_TAKEIN;
                h.part = pi;
                h.plen = plen;
                h.pmover = pmover;
                h.plined = true;
                h.holds = false;
                h.hlook = LOOK_NONE;
                h.t[0] = x.t[0] + self.bare_max - (plen + self.n(I_R_EXTRA));
                h.t[9] = 1.0;
                let ph = self.predict(&h, &mut meter);
                let (vh, _, _) = self.value_terms_af(&ph, body, false, af);
                let oh = self.optimism(ph.nn, drive);
                if vh + oh > 0.0 {
                    v = (v0 + op + a_look * (vh + oh)) / (self.mins(0) + a_look * self.mins(ACT_TAKEIN));
                }
            }
        }
        let a_make = self.n(I_A_MAKE);
        if in_opts && a_make > 0.0 && x.has_t && x.act >= 4 && x.act <= 8 && x.act != ACT_TAKEIN {
            if let (Some(mi), Some((pi, plen, pmover))) = (self.make_find(x.act, x.part, x.hlook, x.tlook), self.taker) {
                let m = &self.makes[mi];
                let mut e = 0.0f64;
                for &(lk, c, tt, tk) in m.outs.iter() {
                    let mut h = Raw::empty();
                    h.act = ACT_TAKEIN;
                    h.part = pi;
                    h.plen = plen;
                    h.pmover = pmover;
                    h.plined = true;
                    h.has_t = true;
                    h.tlook = lk;
                    h.t = tt;
                    h.t[9] = 1.0;
                    h.tk = tk;
                    h.b = *body;
                    let ph = self.predict(&h, &mut meter);
                    let (vh, _, _) = self.value_terms_af(&ph, body, false, af);
                    let oh = self.optimism(ph.nn, drive);
                    e = e.max(c / (m.tries + 1.0) * (vh + oh));
                }
                if e > 0.0 {
                    v = (v * self.mins(x.act) + a_make * e) / (self.mins(x.act) + a_make * (self.mins(0) + self.mins(ACT_TAKEIN)));
                }
            }
        }
        if x.is_place && x.part != PART_FRONTIER {
            let su = self.s_units();
            let g = guard();
            let pr = su * (self.n(I_A_PROM) * self.water_w(body[1]) * x.pl[1] + self.n(I_A_PROM_E) * self.n(I_A_RES) * x.pl[2] / body[0].max(g));
            v += pr / self.mins(ACT_GOTO);
        }
        if self.way == 15 {
            if let Some(k) = Self::f_kind(x) {
                if af != 0.0 {
                    let s = self.s_units();
                    let mr = body[0].max(guard());
                    let ww = self.water_w(body[1]);
                    let dr = self.f_pool[k].3[0] - self.f_pool[0].3[0];
                    let dw = self.f_pool[k].3[1] - self.f_pool[0].3[1];
                    v += af * (s * self.n(I_A_RES) * dr / mr - s * ww * dw) / (self.mins(x.act) + F_WIN);
                }
            }
        }
        v
    }

    /// ARM F: the act just ended (`prev`, `minutes` long, from the minute `clock`): its change of reserve and water,
    /// spread evenly over its minutes, goes pro rata into every window open (each holds only what came after its own act
    /// ended); a window whose 30 minutes have passed closes into its kind's pooled record at the usual rate; then the act
    /// just ended opens its own window if it is of a kind. A window cut by death or the end of the run never closes.
    fn f_step(&mut self, prev: &Raw, o: &Outcome, minutes: f64) {
        let c = |k: usize| o.need_change.get(k).copied().unwrap_or(0.0) / minutes;
        let rate = [c(R_RES), c(R_WAT)];
        let a0 = self.clock;
        let a1 = self.clock + minutes;
        let floor = 1.0 / self.sq(I_FLOOR_ROOT).max(1.0);
        let mut keep: Vec<(usize, f64, [f64; 2])> = Vec::with_capacity(self.f_open.len() + 1);
        for &(k, start, mut sums) in self.f_open.iter() {
            let lo = (a0 - start).max(0.0);
            let hi = (a1 - start).min(F_WIN);
            let cover = (hi - lo).max(0.0);
            for q in 0..2 {
                sums[q] += rate[q] * cover;
            }
            if a1 - start >= F_WIN {
                let p = &mut self.f_pool[k];
                p.2 += 1.0;
                let r = (1.0 / p.2).max(floor);
                for q in 0..2 {
                    p.3[q] += r * (sums[q] - p.3[q]);
                }
            } else {
                keep.push((k, start, sums));
            }
        }
        self.f_open = keep;
        if let Some(k) = Self::f_kind(prev) {
            self.f_open.push((k, a1, [0.0; 2]));
        }
    }

    /// MEASURING only: the slow part's guess of output j split by input: each of the NB body amounts (its bumps and its
    /// straight line), the bias, and all else; each copy's share halved, as `predict` mixes them. Read by no choice.
    fn slow_by_input(&self, x: &Raw, j: usize) -> ([f64; NB], f64, f64) {
        let mut fs = [[(0usize, 0.0f64); MAXF]; 2];
        let mut cnt = [0usize; 2];
        self.features(x, &mut fs, &mut cnt);
        let mut by = [0.0; NB];
        let (mut bias, mut other) = (0.0, 0.0);
        for c in 0..2 {
            let b = Self::base(x.act, c);
            for i in 0..cnt[c] {
                let (slot, wt) = fs[c][i];
                let v = 0.5 * wt * self.w[(b + slot) * NO + j];
                if slot >= F_B && slot < F_B + NB * NS {
                    by[(slot - F_B) / NS] += v;
                } else if slot >= F_LIN && slot < F_LIN + NB {
                    by[slot - F_LIN] += v;
                } else if slot == F_BIAS {
                    bias += v;
                } else {
                    other += v;
                }
            }
        }
        (by, bias, other)
    }

    /// The novelty bonus: BETA / (1 + n)^2.
    fn bonus(&self, n: f64) -> f64 {
        let d = 1.0 + n;
        self.n(I_BETA) / (d * d)
    }

    fn visits(&self, bx: i32, by: i32) -> f64 {
        match self.visited.binary_search_by(|v| (v.0, v.1).cmp(&(bx, by))) {
            Ok(i) => self.visited[i].2,
            Err(_) => 0.0,
        }
    }

    fn visit(&mut self, bx: i32, by: i32, k: f64) {
        match self.visited.binary_search_by(|v| (v.0, v.1).cmp(&(bx, by))) {
            Ok(i) => self.visited[i].2 += k,
            Err(i) => {
                if self.visited.len() < NVISIT {
                    self.visited.insert(i, (bx, by, k));
                }
            }
        }
    }

    /// The weight of a change of the water reading at owed x: A_WAT / (L_WAT - x) once x reaches X0_W, else nothing (a
    /// small debt costs nothing to carry, and filling it at once only adds trips).
    fn water_w(&self, x: f64) -> f64 {
        if x < self.n(I_X0_W) {
            return 0.0;
        }
        self.n(I_A_WAT) / (self.n(I_L_WAT) - x).max(guard())
    }

    /// The minutes an option's value is spread over: the act's mean minutes when V_RATE is 1, one when it is 0.
    fn mins(&self, act: u8) -> f64 {
        1.0 + self.n(I_V_RATE) * (self.act_min[(act as usize).min(NA - 1)].max(1.0) - 1.0)
    }

    /// The drive: the largest of A x S x G / (distance to the line) over reserve and water.
    fn drive(&self, body: &[f64; NB]) -> f64 {
        let s = self.s_units();
        let g = guard();
        let r = s * self.n(I_A_RES) * self.n(I_G_RES) / body[0].max(g);
        let w = s * self.n(I_G_WAT) * self.water_w(body[1]);
        r.max(w)
    }

    /// Optimism for something met n times, at this drive.
    fn optimism(&self, n: f64, drive: f64) -> f64 {
        let d = 1.0 + n;
        self.n(I_OPT) * drive / (d * d)
    }

    /// The value of an option from its guess, at this body. What is learned to follow the act (the later changes and
    /// novelty) counts with the weight A_F, and not at all for a walk to a place or block, which is valued by what the
    /// place promises (or by optimism) instead.
    fn value(&self, p: &Pred, body: &[f64; NB], walk: bool) -> (f64, [f64; 3]) {
        let (v, parts, _) = self.value_terms(p, body, walk);
        (v, parts)
    }

    /// As `value`, with its nine parts apart (`WHY_NAMES` 0 to 8), summed in the same order.
    fn value_terms(&self, p: &Pred, body: &[f64; NB], walk: bool) -> (f64, [f64; 3], [f64; 9]) {
        self.value_terms_af(p, body, walk, self.n(I_A_F))
    }

    /// `value_terms` with the weight A_F (place 55) given (MEASURING only: the opening print's recount calls it with
    /// other weights; every choice calls it with place 55's own through `value_terms`).
    fn value_terms_af(&self, p: &Pred, body: &[f64; NB], walk: bool, af_list: f64) -> (f64, [f64; 3], [f64; 9]) {
        let s = self.s_units();
        let g = guard();
        let mr = body[0].max(g);
        let ww = self.water_w(body[1]);
        let md = (self.n(I_L_DMG) - body[2]).max(g);
        let b = &p.blend;
        // ARM F (way 15): place 55 weighs only arm F's credit; the learned later changes stay at 0 on every option
        let af = if walk || self.way == 15 { 0.0 } else { af_list };
        let dmg = b[O_DMG] + af * b[O_FDMG] + p.trust_slow * (p.spread[O_DMG] + af * p.spread[O_FDMG]);
        let parts = [s * self.n(I_A_RES) * (b[O_RES] + af * b[O_FRES]) / mr, -s * ww * (b[O_WAT] + af * b[O_FWAT]), -s * self.n(I_A_DMG) * dmg / md];
        let at = self.sq(I_A_TIRED);
        let tired = -s * at * at * b[O_TIRED];
        let cold = -s * self.sq(I_A_COLD) * b[O_COLD];
        let unc = p.trust_slow * s * (self.n(I_A_RES).abs() * (p.spread[O_RES] + af * p.spread[O_FRES]) / mr + ww.abs() * (p.spread[O_WAT] + af * p.spread[O_FWAT]));
        // changing a thing is worth V_CHANGED the first time and fades as novelty does
        let d = 1.0 + p.nn;
        let t = [parts[0], parts[1], parts[2], tired, cold, self.n(I_V_CHANGED) * b[O_CHANGED] / (d * d), self.bonus(p.nn), af * b[O_FNOV], self.n(I_DIS) * unc];
        let v = t[0] + t[1] + t[2] + t[3] + t[4] + t[5] + t[6] + t[7] + t[8];
        (v, parts, t)
    }

    /// One step of the slow part toward `target` on the outputs `mask` keeps.
    fn learn_slow(&mut self, x: &Raw, target: &[f64; NO], mask: &[bool; NO], meter: &mut Meter) {
        let (y, fs, cnt) = self.slow(x, meter);
        self.w_gen += 1;
        let alpha = self.n(I_ALPHA).max(0.0);
        for c in 0..2 {
            let mut norm = 0.0;
            for i in 0..cnt[c] {
                norm += fs[c][i].1 * fs[c][i].1;
            }
            let step = alpha / norm.max(guard());
            let mut e = [0.0; NO];
            for j in 0..NO {
                if mask[j] {
                    e[j] = step * (target[j] - y[c][j]);
                }
            }
            let b = Self::base(x.act, c);
            for i in 0..cnt[c] {
                let (slot, wt) = fs[c][i];
                let row = &mut self.w[(b + slot) * NO..(b + slot + 1) * NO];
                for j in 0..NO {
                    row[j] += e[j] * wt;
                }
            }
            meter.add((cnt[c] * NO) as u64);
        }
    }

    /// The fast part: the entry for `key`, made if missing (the least used entry gives way when full).
    fn entry(&mut self, key: u128) -> usize {
        match self.find(key) {
            Ok(i) => i,
            Err(mut i) => {
                if self.mem.len() >= self.nmem {
                    // the entry with the fewest uses, the oldest among equals
                    let mut worst = 0;
                    for k in 1..self.mem.len() {
                        let (a, b) = (&self.mem[k], &self.mem[worst]);
                        let out = if self.forget_oldest {
                            // arm M1: the longest untouched; then fewer uses; then the older record
                            a.touched < b.touched || (a.touched == b.touched && (a.n < b.n || (a.n == b.n && a.born < b.born)))
                        } else {
                            a.n < b.n || (a.n == b.n && a.stamp < b.stamp)
                        };
                        if out {
                            worst = k;
                        }
                    }
                    self.mem.remove(worst);
                    if worst < i {
                        i -= 1;
                    }
                }
                let mut m = Mem::new(key, self.decisions);
                m.touched = self.clock;
                m.born = self.clock;
                self.mem.insert(i, m);
                i
            }
        }
    }

    /// The fast part learns the residuals `y` of the next outcome, met at store levels `lv`.
    fn learn_fast_next(&mut self, key: u128, y: &[f64; NI], share_known: bool, lv: &[f64; 3]) {
        let i = self.entry(key);
        let kappa = self.n(I_KAPPA);
        let c0 = self.n(I_C0).max(0.0);
        let floor = 1.0 / self.sq(I_FLOOR_ROOT).max(1.0);
        let su = self.s_units();
        let m = &mut self.mem[i];
        // a residual farther from its guess than KAPPA spreads (in value units) in any of the three readings cuts the count
        // back: the old mean is no longer trusted. The same for every outcome; nothing here is about harm.
        let mut miss = [0.0; 3];
        for c in 0..3 {
            miss[c] = su * (y[c] - m.resid(c, lv)).abs();
        }
        // MEASURING only: which readings' misses pass the bar, and whether the count is cut back (read by no choice)
        let mut over = [false; 3];
        for c in 0..3 {
            over[c] = miss[c] > kappa * (m.dev[c] + guard());
        }
        let mut cut = false;
        if m.n > c0 {
            for c in 0..3 {
                if miss[c] > kappa * (m.dev[c] + guard()) {
                    m.n = c0;
                    cut = true;
                    break;
                }
            }
        }
        m.n += 1.0;
        let rate = (1.0 / m.n).max(floor);
        for c in 0..3 {
            m.dev[c] += rate * (miss[c] - m.dev[c]);
            let dx = lv[c] - m.mx[c];
            m.mx[c] += rate * dx;
            m.cxx[c] += rate * (dx * (lv[c] - m.mx[c]) - m.cxx[c]);
            m.cxy[c] += rate * (dx * (y[c] - m.mean[c]) - m.cxy[c]);
        }
        for j in 0..NI {
            if j == O_SHARE && !share_known {
                continue;
            }
            m.mean[j] += rate * (y[j] - m.mean[j]);
        }
        m.stamp = self.decisions;
        m.touched = self.clock;
        self.last_cut = if cut { Some(over) } else { None };
    }

    /// The fast part learns the residuals of the later changes and novelty, met at store levels `lv`.
    fn learn_fast_future(&mut self, key: u128, target: &[f64; 4], lv: &[f64; 3]) {
        let floor = 1.0 / self.sq(I_FLOOR_ROOT).max(1.0);
        if let Ok(i) = self.find(key) {
            let m = &mut self.mem[i];
            let rate = (1.0 / m.n.max(1.0)).max(floor);
            for k in 0..4 {
                if k < 3 {
                    let dx = lv[k] - m.mx[k];
                    m.cxy[3 + k] += rate * (dx * (target[k] - m.mean[O_FRES + k]) - m.cxy[3 + k]);
                }
                m.mean[O_FRES + k] += rate * (target[k] - m.mean[O_FRES + k]);
            }
        }
    }

    /// What the next option promises, as the target of the step before: its next outcome on the three readings and its
    /// novelty, plus what it predicts after itself.
    fn future_target(&self, next: &Raw, minutes: f64, meter: &mut Meter) -> [f64; 4] {
        let p = self.predict(next, meter);
        let h = self.sq(I_H_ROOT).max(1.0);
        let gamma = (1.0 - 1.0 / h).max(0.0);
        let mut g = 1.0;
        let mut k = 0.0;
        while k < minutes {
            g *= gamma;
            k += 1.0;
        }
        let b = &p.blend;
        // held within what the body can hold: the whole reserve of birth (1), the death lines, and the novelty of an
        // unmet thing at every minute of the horizon
        let cap = |x: f64, c: f64| x.max(-c).min(c);
        [
            cap(g * (b[O_RES] + b[O_FRES]), 1.0),
            cap(g * (b[O_WAT] + b[O_FWAT]), self.n(I_L_WAT)),
            cap(g * (b[O_DMG] + b[O_FDMG]), self.n(I_L_DMG)),
            cap(g * (self.bonus(p.n) + b[O_FNOV]), self.n(I_BETA) * h),
        ]
    }

    fn learn_future(&mut self, x: &Raw, target: &[f64; 4], fast_too: bool, meter: &mut Meter) {
        let mut t = [0.0; NO];
        let mut mask = [false; NO];
        for k in 0..4 {
            t[O_FRES + k] = target[k];
            mask[O_FRES + k] = true;
        }
        // the fast part learns the residual over the slow part's guess before this step
        let slow = if fast_too { self.predict(x, meter).slow } else { [0.0; NO] };
        self.learn_slow(x, &t, &mask, meter);
        if fast_too {
            let mut r = [0.0; 4];
            for k in 0..4 {
                r[k] = target[k] - slow[O_FRES + k];
            }
            self.learn_fast_future(x.key(), &r, &levels(&x.b));
        }
    }

    fn outcome_targets(o: &Outcome) -> ([f64; NI], bool) {
        let c = |k: usize| o.need_change.get(k).copied().unwrap_or(0.0);
        let share_known = o.share >= 0.0;
        let y = [c(R_RES), c(R_WAT), c(R_DMG), c(R_TIRED), c(R_COLD), if o.target_changed { 1.0 } else { 0.0 }, if share_known { o.share.min(2.0) } else { 0.0 }, if o.now_holding_row.is_some() { 1.0 } else { 0.0 }];
        (y, share_known)
    }

    /// `gain_w` is the share of the water owed that the act filled; `gain_e` the change of reserve.
    fn remember_place(&mut self, s: &Senses, gain_w: f64, gain_e: f64, worth: f64) {
        if worth <= self.n(I_W_PLACE) {
            return;
        }
        let e = s.inner.get(IN_EAST).copied().unwrap_or(0.0);
        let so = s.inner.get(IN_SOUTH).copied().unwrap_or(0.0);
        let mut near: Option<usize> = None;
        for (i, p) in self.places.iter().enumerate() {
            if (p.e - e).abs() + (p.s - so).abs() <= 1.0 {
                near = Some(i);
                break;
            }
        }
        let i = match near {
            Some(i) => i,
            None => {
                if self.places.len() >= NPLACE {
                    let mut old = 0;
                    for k in 1..self.places.len() {
                        if self.places[k].stamp < self.places[old].stamp {
                            old = k;
                        }
                    }
                    self.pid_next += 1;
                    self.places[old] = Place { e, s: so, wat: 0.0, en: 0.0, n: 0.0, stamp: self.decisions, seen: self.clock, pid: self.pid_next };
                    // ARM P only (way 13): the walk record kept under that slot is cleared, as a record never met
                    if self.way == 13 || self.way == 16 {
                        let mut x = Raw::empty();
                        x.act = ACT_GOTO;
                        x.part = old as u8;
                        x.tlook = LOOK_PLACE;
                        x.is_place = true;
                        if let Ok(k) = self.find(x.key()) {
                            self.mem.remove(k);
                        }
                    }
                    old
                } else {
                    self.pid_next += 1;
                    self.places.push(Place { e, s: so, wat: 0.0, en: 0.0, n: 0.0, stamp: self.decisions, seen: self.clock, pid: self.pid_next });
                    self.places.len() - 1
                }
            }
        };
        let p = &mut self.places[i];
        // the largest share of the water owed that the place filled, and the largest gain of energy there, since a walk
        // there last halved them
        p.wat = p.wat.max(gain_w);
        p.en = p.en.max(gain_e);
        p.n += 1.0;
        p.stamp = self.decisions;
    }

    fn push_moment(&mut self, m: Moment, striking: bool) {
        let h = if striking { 0 } else { 1 };
        let at = if self.store[h].len() < NSTORE {
            self.store[h].push(m);
            self.store[h].len() - 1
        } else {
            let k = self.store_next[h];
            self.store[h][k] = m;
            self.store_next[h] = (k + 1) % NSTORE;
            k
        };
        self.pending = Some((h, at));
    }

    fn replay(&mut self, d: &Draws, meter: &mut Meter) {
        for r in 0..NREPLAY {
            let mut h = r % 2;
            if self.store[h].is_empty() {
                h = 1 - h;
            }
            if self.store[h].is_empty() {
                return;
            }
            let k = d.below(10 + r as u64, self.store[h].len());
            let m = self.store[h][k];
            let mut t = [0.0; NO];
            let mut mask = [false; NO];
            for j in 0..NI {
                t[j] = m.y[j];
                mask[j] = j != O_SHARE || m.share_known;
            }
            self.learn_slow(&m.opt, &t, &mask, meter);
            if m.has_next {
                let ft = self.future_target(&m.next, m.minutes, meter);
                self.learn_future(&m.opt, &ft, false, meter);
            }
        }
    }

    /// The things a take-in could reach now (the reach gap of a take-in on them at or below 0): token, look, amounts.
    fn takeables(&self, s: &Senses, body: &[f64; NB]) -> Vec<(u64, u32, [f64; NT], u16)> {
        let mut v: Vec<(u64, u32, [f64; NT], u16)> = vec![];
        for oi in 0..s.options.len() {
            if s.options[oi].act != ACT_TAKEIN {
                continue;
            }
            let x = self.raw_option(s, oi, body);
            if x.has_t && x.tok != 0 && x.t[0] <= 0.0 && !v.iter().any(|e| e.0 == x.tok) {
                v.push((x.tok, x.tlook, x.t, x.tk));
            }
        }
        v
    }

    fn make_find(&self, act: u8, part: u8, hlook: u32, tlook: u32) -> Option<usize> {
        self.makes.iter().position(|m| m.act == act && m.part == part && m.hlook == hlook && m.tlook == tlook)
    }

    /// SHADOW slot of an act (measuring only): a walk to a remembered place under that place's own number, every other
    /// act (walks to unknown ground among them, all under one slot) under its memory key.
    fn fkey(&self, x: &Raw) -> u128 {
        if x.is_place && x.part != PART_FRONTIER {
            let pid = self.places.get(x.part as usize).map_or(0, |p| p.pid);
            ((LOOK_PLACE as u128) << 64) | ((pid as u128) << 32) | ((ACT_GOTO as u128) << 16) | (0xFD_u128 << 8)
        } else {
            x.key()
        }
    }

    /// SHADOW cell: light reading above a half (2) plus fullness reading above a half (1), both at the decision.
    fn fcell(x: &Raw) -> usize {
        (if x.b[5] > 0.5 { 2 } else { 0 }) + (if x.b[4] > 0.5 { 1 } else { 0 })
    }

    /// SHADOW, measuring only: add the act just ended to every open window, close the windows whose horizon has passed
    /// into the record (a plain running mean), and open one for the act just ended. A window cut by death or the end of
    /// the run is never closed and so never recorded. Read by no choice.
    fn follow_step(&mut self, prev: &Raw, o: &Outcome, minutes: f64) {
        let h = self.sq(I_H_ROOT).max(1.0);
        let gamma = (1.0 - 1.0 / h).max(0.0);
        let hm = h.floor();
        let c = |k: usize| o.need_change.get(k).copied().unwrap_or(0.0) / minutes;
        let rate = [c(R_RES), c(R_WAT), c(R_DMG)];
        let a0 = self.clock;
        let a1 = self.clock + minutes;
        // gamma^k for k = 0 .. the horizon
        let mut gk: Vec<f64> = vec![1.0];
        while (gk.len() as f64) <= hm {
            let last = gk[gk.len() - 1];
            gk.push(last * gamma);
        }
        let mut closed: Vec<(u128, usize, [f64; 3], u8)> = vec![];
        let mut keep: Vec<(u128, usize, f64, [f64; 3], u8)> = vec![];
        for w in self.follow_open.iter() {
            let (key, cell, start, mut sums, kind) = *w;
            // minutes k (1 = the first minute after the act ended) this act covers, up to the horizon
            let lo = (a0 - start).max(0.0);
            let hi = (a1 - start).min(hm);
            let mut k = lo + 1.0;
            let mut wsum = 0.0;
            while k <= hi {
                wsum += gk[(k as usize).min(gk.len() - 1)];
                k += 1.0;
            }
            for q in 0..3 {
                sums[q] += rate[q] * wsum;
            }
            if a1 - start >= hm {
                closed.push((key, cell, sums, kind));
            } else {
                keep.push((key, cell, start, sums, kind));
            }
        }
        self.follow_open = keep;
        for (key, cell, sums, kind) in closed.into_iter() {
            let at = match self.follow.binary_search_by(|e| e.0.cmp(&key)) {
                Ok(i) => i,
                Err(i) => {
                    self.follow.insert(i, (key, [(0.0, [0.0; 3]); 4]));
                    i
                }
            };
            let r = &mut self.follow[at].1[cell];
            r.0 += 1.0;
            for q in 0..3 {
                r.1[q] += (sums[q] - r.1[q]) / r.0;
            }
            // BUILD PRINT (measuring): one closed window
            if trace_on() {
                eprintln!("BRAINA_FOLLOW bid={} kind={} cell={} res={:.6} wat={:.6} dmg={:.6}", self.bid, kind, cell, sums[0], sums[1], sums[2]);
            }
        }
        let kind = if prev.act == ACT_GOTO && prev.part == PART_FRONTIER {
            1
        } else if prev.act == ACT_GOTO {
            2
        } else if prev.act == 0 {
            3
        } else {
            10 + prev.act
        };
        let key = self.fkey(prev);
        self.follow_open.push((key, Self::fcell(prev), a1, [0.0; 3], kind));
    }

    /// SHADOW, measuring only: what the record says follows the act `x`, read with one cell (the slot's mean over all
    /// cells), two cells (light bit) or four cells; a cell with n trials leans n/(n+KB) on its own mean against the slot's.
    fn follow_read(&self, x: &Raw, cells: usize) -> [f64; 3] {
        let key = self.fkey(x);
        let e = match self.follow.binary_search_by(|e| e.0.cmp(&key)) {
            Ok(i) => &self.follow[i].1,
            Err(_) => return [0.0; 3],
        };
        let mut all = (0.0, [0.0; 3]);
        for c in e.iter() {
            all.0 += c.0;
            for q in 0..3 {
                all.1[q] += c.0 * c.1[q];
            }
        }
        if all.0 <= 0.0 {
            return [0.0; 3];
        }
        let mut slot = [0.0; 3];
        for q in 0..3 {
            slot[q] = all.1[q] / all.0;
        }
        let cell = Self::fcell(x);
        let pick: Vec<usize> = match cells {
            1 => return slot,
            2 => vec![cell & 2, (cell & 2) + 1],
            _ => vec![cell],
        };
        let mut n = 0.0;
        let mut s = [0.0; 3];
        for &c in pick.iter() {
            n += e[c].0;
            for q in 0..3 {
                s[q] += e[c].0 * e[c].1[q];
            }
        }
        let kb = self.n(I_KB);
        let w = n / (n + kb);
        let mut out = [0.0; 3];
        for q in 0..3 {
            let own = if n > 0.0 { s[q] / n } else { 0.0 };
            out[q] = w * own + (1.0 - w) * slot[q];
        }
        out
    }

    /// SHADOW, measuring only (the record on one clock): open a window for the act just ended at its decision's minute,
    /// add this act's change of the five priced readings (spread evenly over its minutes) to every open window, and close
    /// the windows whose horizon has passed into the record (a plain running mean) and into the animal's all-acts mean of
    /// the cell. A window cut by death or the end of the run is never closed (dropped). Read by no choice.
    fn clock_step(&mut self, prev: &Raw, o: &Outcome, minutes: f64) {
        let h = self.sq(I_H_ROOT).max(1.0);
        let gamma = (1.0 - 1.0 / h).max(0.0);
        let hm = h.floor();
        let c = |k: usize| o.need_change.get(k).copied().unwrap_or(0.0) / minutes;
        let rate = [c(R_RES), c(R_WAT), c(R_DMG), c(R_TIRED), c(R_COLD)];
        let a0 = self.clock;
        let a1 = self.clock + minutes;
        let kind = if prev.act == ACT_GOTO && prev.part == PART_FRONTIER {
            1
        } else if prev.act == ACT_GOTO {
            2
        } else if prev.act == 0 {
            3
        } else {
            10 + prev.act
        };
        let key = self.fkey(prev);
        self.clock_open.push((key, Self::fcell(prev), a0, [0.0; 5], kind));
        let mut gk: Vec<f64> = vec![1.0];
        while (gk.len() as f64) <= hm {
            let last = gk[gk.len() - 1];
            gk.push(last * gamma);
        }
        let mut closed: Vec<(u128, usize, [f64; 5], u8)> = vec![];
        let mut keep: Vec<(u128, usize, f64, [f64; 5], u8)> = vec![];
        for w in self.clock_open.iter() {
            let (key, cell, start, mut sums, kind) = *w;
            let lo = (a0 - start).max(0.0);
            let hi = (a1 - start).min(hm);
            let mut k = lo + 1.0;
            let mut wsum = 0.0;
            while k <= hi {
                wsum += gk[(k as usize).min(gk.len() - 1)];
                k += 1.0;
            }
            for q in 0..5 {
                sums[q] += rate[q] * wsum;
            }
            if a1 - start >= hm {
                closed.push((key, cell, sums, kind));
            } else {
                keep.push((key, cell, start, sums, kind));
            }
        }
        self.clock_open = keep;
        for (key, cell, sums, kind) in closed.into_iter() {
            let at = match self.clock_rec.binary_search_by(|e| e.0.cmp(&key)) {
                Ok(i) => i,
                Err(i) => {
                    self.clock_rec.insert(i, (key, [(0.0, [0.0; 5]); 4]));
                    i
                }
            };
            let r = &mut self.clock_rec[at].1[cell];
            r.0 += 1.0;
            for q in 0..5 {
                r.1[q] += (sums[q] - r.1[q]) / r.0;
            }
            let a = &mut self.clock_all[cell];
            a.0 += 1.0;
            for q in 0..5 {
                a.1[q] += (sums[q] - a.1[q]) / a.0;
            }
            // BUILD PRINT (measuring): one closed window on one clock
            if trace_on() {
                eprintln!(
                    "BRAINA_CLOCK bid={} kind={} cell={} res={:.6} wat={:.6} dmg={:.6} tired={:.6} cold={:.6}",
                    self.bid, kind, cell, sums[0], sums[1], sums[2], sums[3], sums[4]
                );
            }
        }
    }

    /// SHADOW, measuring only: the one-clock guess for the act `x` in its cell: w = n/(n+KB) on the cell's own mean against
    /// the slot's all-cells mean; a slot with no closed window takes the animal's all-acts mean in that cell. `belief`
    /// (reserve change X, k made-up trials) is added to a move-on's light-and-not-full cell, its other four readings the
    /// animal's all-acts mean in that cell so far; the made-up trials count in the cell's and the slot's trials. Also gives
    /// the cell's own measured trials and reserve mean (without the belief).
    fn clock_guess(&self, x: &Raw, belief: Option<(f64, f64)>) -> ([f64; 5], f64, f64) {
        let key = self.fkey(x);
        let cell = Self::fcell(x);
        let mut cells = match self.clock_rec.binary_search_by(|e| e.0.cmp(&key)) {
            Ok(i) => self.clock_rec[i].1,
            Err(_) => [(0.0, [0.0; 5]); 4],
        };
        let own = (cells[cell].0, cells[cell].1[0]);
        if let Some((xr, k)) = belief {
            if x.act == 2 && cell == 2 && k > 0.0 {
                let mut fake = self.clock_all[2].1;
                fake[0] = xr;
                let c = &mut cells[2];
                let n = c.0 + k;
                for q in 0..5 {
                    c.1[q] = (c.0 * c.1[q] + k * fake[q]) / n;
                }
                c.0 = n;
            }
        }
        let mut all = (0.0, [0.0; 5]);
        for c in cells.iter() {
            all.0 += c.0;
            for q in 0..5 {
                all.1[q] += c.0 * c.1[q];
            }
        }
        if all.0 <= 0.0 {
            return (self.clock_all[cell].1, own.0, own.1);
        }
        let kb = self.n(I_KB);
        let n = cells[cell].0;
        let w = n / (n + kb);
        let mut out = [0.0; 5];
        for q in 0..5 {
            out[q] = w * cells[cell].1[q] + (1.0 - w) * all.1[q] / all.0;
        }
        (out, own.0, own.1)
    }

    /// SHADOW, measuring only: the one-clock worth, the prices of the moment applied as `value_terms` prices an act's own
    /// change (reserve, water, damage against their lines; tiredness and cold in straight lines), not divided by minutes.
    fn clock_price(&self, g: &[f64; 5], body: &[f64; NB]) -> f64 {
        let s = self.s_units();
        let gd = guard();
        let mr = body[0].max(gd);
        let ww = self.water_w(body[1]);
        let md = (self.n(I_L_DMG) - body[2]).max(gd);
        let at = self.sq(I_A_TIRED);
        s * self.n(I_A_RES) * g[0] / mr - s * ww * g[1] - s * self.n(I_A_DMG) * g[2] / md - s * at * at * g[3] - s * self.sq(I_A_COLD) * g[4]
    }

    /// ARM I only, at birth: the slow part's weights of three slots set so that each copy's guess of one reading is X x u
    /// (or X x (1 - u)), u the squashed target amount as `bumps` makes it. Each copy reads an amount as a straight-line mix
    /// of its two nearest knots, so a weight of X x u_knot at every knot gives X x u exactly. Nothing else is set.
    fn set_beliefs(&mut self) {
        let slots: Vec<(u8, usize, usize, f64, bool)> = if self.way == 14 {
            // ARM J: three free slots; each index number's whole part of its absolute value, wrapped over its range; a
            // negative amount number means "falls with the amount"
            (0..NJ)
                .map(|s| {
                    let b = I_J + 4 * s;
                    let a = self.n(b);
                    let k = self.n(b + 1);
                    let r = self.n(b + 2);
                    ((a.abs() as usize % J_ACTS) as u8, k.abs() as usize % NT, [O_RES, O_WAT, O_DMG][r.abs() as usize % J_READS], self.n(b + 3), k < 0.0)
                })
                .collect()
        } else {
            vec![(ACT_TAKEIN, 7usize, O_WAT, self.n(I_X1), false), (ACT_TAKEIN, 3, O_RES, self.n(I_X2), true), (4u8, 3, O_DMG, self.n(I_X3), false)]
        };
        // the cells a slot writes are first set to 0, so that handing the list over twice before birth gives the same
        // weights (arm I set them; two slots on one cell add)
        for &(act, k, out, x, _) in slots.iter() {
            if x != 0.0 {
                self.clear_belief(act, k, out);
            }
        }
        for &(act, k, out, x, falls) in slots.iter() {
            if x != 0.0 {
                self.add_belief(act, k, out, x, falls);
            }
        }
    }

    /// ARMS I and J: set to 0 the cells `add_belief` writes for act `act`, target amount `k`, output `out`.
    fn clear_belief(&mut self, act: u8, k: usize, out: usize) {
        self.w_gen += 1;
        for c in 0..2 {
            let b = Self::base(act, c);
            let n = if c == 0 { K } else { K + 1 };
            for j in 0..n {
                self.w[(b + F_T + k * NS + j) * NO + out] = 0.0;
            }
        }
    }

    /// ARMS I and J: add to the slow part's weights (both copies) for act `act`, target amount `k`, output `out` the belief
    /// X x u (or X x (1 - u)) at every knot.
    fn add_belief(&mut self, act: u8, k: usize, out: usize, x: f64, falls: bool) {
        self.w_gen += 1;
        let d = 2.0 / (K as f64 - 1.0);
        for c in 0..2 {
            let b = Self::base(act, c);
            // copy 0: K knots from -1, spaced d; copy 1: K + 1 knots from -1 - d/2, spaced d
            let (n, u0) = if c == 0 { (K, -1.0) } else { (K + 1, -1.0 - 0.5 * d) };
            for j in 0..n {
                let u = u0 + j as f64 * d;
                let slot = F_T + k * NS + j;
                self.w[(b + slot) * NO + out] += x * if falls { 1.0 - u } else { u };
            }
        }
    }

    /// SHADOW, measuring only: `clock_price`'s five terms apart (reserve, water, damage, tiredness, cold).
    fn clock_parts(&self, g: &[f64; 5], body: &[f64; NB]) -> [f64; 5] {
        let s = self.s_units();
        let gd = guard();
        let mr = body[0].max(gd);
        let ww = self.water_w(body[1]);
        let md = (self.n(I_L_DMG) - body[2]).max(gd);
        let at = self.sq(I_A_TIRED);
        [s * self.n(I_A_RES) * g[0] / mr, -s * ww * g[1], -s * self.n(I_A_DMG) * g[2] / md, -s * at * at * g[3], -s * self.sq(I_A_COLD) * g[4]]
    }

    /// SHADOW, measuring only: the one-clock guess for "a walk to a remembered place" with every place's record pooled
    /// into one (same cells), read as `clock_guess` reads a slot.
    fn clock_pooled_place(&self, cell: usize) -> [f64; 5] {
        let mut cells = [(0.0, [0.0; 5]); 4];
        for (key, cs) in self.clock_rec.iter() {
            let is_place = (key >> 64) as u32 == LOOK_PLACE && ((key >> 8) & 0xff) as u8 == 0xFD && ((key >> 16) & 0xff) as u8 == ACT_GOTO;
            if !is_place {
                continue;
            }
            for c in 0..4 {
                let n = cells[c].0 + cs[c].0;
                if n > 0.0 {
                    for q in 0..5 {
                        cells[c].1[q] = (cells[c].0 * cells[c].1[q] + cs[c].0 * cs[c].1[q]) / n;
                    }
                }
                cells[c].0 = n;
            }
        }
        let mut all = (0.0, [0.0; 5]);
        for c in cells.iter() {
            all.0 += c.0;
            for q in 0..5 {
                all.1[q] += c.0 * c.1[q];
            }
        }
        if all.0 <= 0.0 {
            return self.clock_all[cell].1;
        }
        let kb = self.n(I_KB);
        let n = cells[cell].0;
        let w = n / (n + kb);
        let mut out = [0.0; 5];
        for q in 0..5 {
            out[q] = w * cells[cell].1[q] + (1.0 - w) * all.1[q] / all.0;
        }
        out
    }

    /// SHADOW, measuring only: what followed, valued at the prices of this moment as an act's own change is valued
    /// (reserve, water, damage parts of `value_terms`, no spread, no A_F), for the whole act.
    fn follow_price(&self, f: &[f64; 3], body: &[f64; NB]) -> f64 {
        let s = self.s_units();
        let g = guard();
        let mr = body[0].max(g);
        let ww = self.water_w(body[1]);
        let md = (self.n(I_L_DMG) - body[2]).max(g);
        s * self.n(I_A_RES) * f[0] / mr - s * ww * f[1] - s * self.n(I_A_DMG) * f[2] / md
    }

    /// MEASURING only (read by no choice): the named numbers `explain` gives beside the parts, per offered option of the
    /// last decision, made from what that decision kept (`Measured`). Everything read here is as it was when the decision
    /// valued its options: nothing it reads is changed between the valuing and `explain`, except the slow part, whose
    /// two guesses for a rest were taken at the decision.
    fn measure_terms(&self, mk: &Measured) -> Vec<Vec<(&'static str, f64)>> {
        let raws = &mk.raws;
        let preds = &mk.preds;
        let vals = &mk.vals;
        let split = &mk.split;
        let body = mk.body;
        let here = mk.here;
        let pick = mk.pick;
        let rule = mk.rule;
        let best = mk.best;
        let pick_mark = mk.pick_mark;
        let desperate = mk.desperate;
        let rich = mk.rich;
        let chance = mk.chance;
        let n_off_kept = mk.n_off;
        let mut why_x: Vec<Vec<(&'static str, f64)>> = Vec::with_capacity(n_off_kept);
        for i in 0..n_off_kept {
            let x = &raws[i];
            let p = preds[i];
            let (w_seen, w_pull, why_div, a3) = mk.opts[i];
            // MEASURING only (read by no choice; its own meter, so the cost count is as before): raw guesses in
            // millionths of a reading, for the whole act, before any weighing
            let mut xs: Vec<(&'static str, f64)> = vec![];
            const U: f64 = 1_000_000.0;
            // SHADOW: what the record says follows this act, valued now, per minute of the act as its own change
            // is, read with one, two and four cells
            // ARM W's count for this option's look and act, and its pull (whole act, as the optimism is)
            xs.push(("w_seen", w_seen));
            xs.push(("w_pull", w_pull));
            xs.push(("w_n", self.w_n as f64));
            // ARM F, on an offered option with no thing as target: kind, own count, pooled count, the three weights, the
            // pooled means of the five readings, what follows this kind and what follows rest (reserve, water), the
            // credit added (a value a minute; nothing changes between the decision and this reading)
            if let Some(k) = if self.way == 15 { Self::f_kind(x) } else { None } {
                let (wo, wp, wg) = self.f_weights(p.n, k);
                let pl = &self.f_pool[k];
                xs.push(("k_kind", k as f64));
                xs.push(("k_n", p.n));
                xs.push(("k_N", pl.0));
                xs.push(("k_wown", wo));
                xs.push(("k_wpool", (1.0 - wo) * wp));
                xs.push(("k_wgen", wg));
                const KP: [&str; 5] = ["k_res_u", "k_wat_u", "k_dmg_u", "k_tired_u", "k_cold_u"];
                for j in 0..5 {
                    xs.push((KP[j], pl.1[j] * U));
                }
                xs.push(("f_n", pl.2));
                xs.push(("f_res_u", pl.3[0] * U));
                xs.push(("f_wat_u", pl.3[1] * U));
                xs.push(("f_rest_res_u", self.f_pool[0].3[0] * U));
                xs.push(("f_rest_wat_u", self.f_pool[0].3[1] * U));
                xs.push(("f_credit", self.f_credit(k, x.act, &body)));
            }
            const FF: [&str; 3] = ["ff1", "ff2", "ff4"];
            for (j, &c) in [1usize, 2, 4].iter().enumerate() {
                let f = self.follow_read(x, c);
                xs.push((FF[j], self.follow_price(&f, &body) / why_div.max(guard())));
            }
            if i == 0 {
                if let Some((ld, lc, lm)) = self.last_out {
                    xs.push(("last_dmg_u", ld * U));
                    xs.push(("last_cold_u", lc * U));
                    xs.push(("last_min", lm));
                }
                xs.push(("light", body[5]));
                xs.push(("tired_r", body[3]));
                if let Some(c) = self.last_cut {
                    xs.push(("cut_r", c[0] as u8 as f64));
                    xs.push(("cut_w", c[1] as u8 as f64));
                    xs.push(("cut_d", c[2] as u8 as f64));
                }
            }
            if x.act == ACT_TAKEIN {
                let af = self.n(I_A_F);
                xs.push(("g_dmg_u", p.blend[O_DMG] * U));
                xs.push(("g_dmgw_u", (p.blend[O_DMG] + af * p.blend[O_FDMG] + p.trust_slow * (p.spread[O_DMG] + af * p.spread[O_FDMG])) * U));
                // MEASURING only (H4, FICKLE_H4=1): the weight of the damage part, value_terms' s x A_DMG / max(L_DMG - damage,
                // guard), its pieces, and the guess's own pieces (future damage, the spread, the slow part's trust)
                if crate::decisions::h4_on() {
                    let su = self.s_units();
                    let md = (self.n(I_L_DMG) - body[2]).max(guard());
                    xs.push(("w_dmg", su * self.n(I_A_DMG) / md));
                    xs.push(("s_u", su));
                    xs.push(("a_dmg", self.n(I_A_DMG)));
                    xs.push(("l_dmg", self.n(I_L_DMG)));
                    xs.push(("a_f", af));
                    xs.push(("dmg_r", body[2]));
                    xs.push(("g_fdmg_u", p.blend[O_FDMG] * U));
                    xs.push(("g_spr_u", p.spread[O_DMG] * U));
                    xs.push(("g_fspr_u", p.spread[O_FDMG] * U));
                    xs.push(("trust_slow", p.trust_slow));
                }
                xs.push(("g_dmgs_u", p.slow[O_DMG] * U));
                // the fast memory's own figure (slow part + its residual), its residual alone, and the key it is kept
                // under (target look, part, beyond reach) with the row's hardness (-1 until touched)
                xs.push(("g_dmgf_u", p.fast[O_DMG] * U));
                xs.push(("g_dmgr_u", (p.fast[O_DMG] - p.slow[O_DMG]) * U));
                xs.push(("key_look", x.tlook as f64));
                xs.push(("key_part", x.part as f64));
                xs.push(("key_reach", x.reach_bit() as f64));
                xs.push(("hard", if x.tk & (1 << 3) != 0 { x.t[3] } else { -1.0 }));
                let (shn, shd) = match self.shadow.binary_search_by(|e| e.0.cmp(&x.key())) {
                    Ok(k) => (self.shadow[k].1, self.shadow[k].2[2]),
                    Err(_) => (0.0, 0.0),
                };
                xs.push(("sh_n", shn));
                xs.push(("sh_dmg_u", shd * U));
                // the guess of harm with the plain count in place of the brain's count (brain-a-rec's formula)
                if p.n > 0.0 {
                    let kb = self.n(I_KB).max(0.0);
                    let tp = if shn + kb > 0.0 { kb / (shn + kb) } else { 1.0 };
                    xs.push(("g_dmg_pn_u", (tp * p.slow[O_DMG] + (1.0 - tp) * p.fast[O_DMG]) * U));
                }
                // the reserve change of the bite: the chooser's blend, the record (memory's own figure), the slow part,
                // and the record's share w = n / (n + KB)
                xs.push(("g_wat_u", p.blend[O_WAT] * U));
                xs.push(("g_res_u", p.blend[O_RES] * U));
                xs.push(("g_resf_u", p.fast[O_RES] * U));
                xs.push(("g_ress_u", p.slow[O_RES] * U));
                xs.push(("w_rec", 1.0 - p.trust_slow));
                xs.push(("t_gap", x.t[0]));
                xs.push(("t_w", x.t[2]));
                xs.push(("wmax_paid", self.wmax_paid));
            }
            if x.has_t && (x.act == ACT_TAKEIN || x.act == 4) {
                // ARM I's slots seen (every name): the target's wetness and hardness (-1 unknown), squashed as
                // `bumps` squashes them, and the slow part's guess of reserve, water and damage (millionths)
                let sq = |v: f64, sc: f64| {
                    let z = v / sc.max(guard());
                    z / (1.0 + z.abs())
                };
                let hk = x.tk & (1 << 3) != 0;
                xs.push(("t_wet", x.t[7]));
                xs.push(("u_wet", sq(x.t[7], self.sq(I_SCALE_T + 7))));
                xs.push(("t_hard", if hk { x.t[3] } else { -1.0 }));
                xs.push(("u_hard", if hk { sq(x.t[3], self.sq(I_SCALE_T + 3)) } else { -1.0 }));
                xs.push(("bs_res_u", p.slow[O_RES] * U));
                xs.push(("bs_wat_u", p.slow[O_WAT] * U));
                xs.push(("bs_dmg_u", p.slow[O_DMG] * U));
                // on a strike, the blended guess of damage the choice uses (record and slow part together); a take-in
                // prints it above, with g_wat_u and g_res_u
                if x.act == 4 {
                    xs.push(("g_dmg_u", p.blend[O_DMG] * U));
                }
            }
            if x.act == 2 {
                // the move-on option: the fast memory's own figure (the record under brain-a-rec; slow + residual
                // under the old names) and the slow part's, of reserve, water, damage, tiredness and cold, for the
                // whole act; the shadow's plain count and plain means
                const MO_F: [&str; 5] = ["mo_f_res_u", "mo_f_wat_u", "mo_f_dmg_u", "mo_f_tired_u", "mo_f_cold_u"];
                const MO_S: [&str; 5] = ["mo_s_res_u", "mo_s_wat_u", "mo_s_dmg_u", "mo_s_tired_u", "mo_s_cold_u"];
                for j in 0..5 {
                    xs.push((MO_F[j], p.fast[j] * U));
                    xs.push((MO_S[j], p.slow[j] * U));
                }
                xs.push(("mo_mins", self.mins(2)));
                if let Ok(k) = self.shadow.binary_search_by(|e| e.0.cmp(&x.key())) {
                    xs.push(("mo_sh_n", self.shadow[k].1));
                    xs.push(("mo_sh_res_u", self.shadow[k].2[0] * U));
                    xs.push(("mo_sh_wat_u", self.shadow[k].2[1] * U));
                    xs.push(("mo_sh_dmg_u", self.shadow[k].2[2] * U));
                }
            }
            if x.act == 3 {
                let (p0_cold, by, bias, other) = a3.unwrap_or((0.0, [0.0; NB], 0.0, 0.0));
                xs.push(("g_cold_u", p.blend[O_COLD] * U));
                xs.push(("g_cold_t0_u", p0_cold * U));
                xs.push(("g_cold_fast_u", (p.blend[O_COLD] - p.slow[O_COLD]) * U));
                // the record it read: its count (the trials behind it, after any cut back), its stored cold value,
                // the slow part's cold value, and the record's share w = n / (n + KB) (the chooser's blend is
                // w x record + (1 - w) x slow under brain-a-rec)
                xs.push(("r_n", p.n));
                xs.push(("r_cold_rec_u", p.fast[O_COLD] * U));
                xs.push(("r_cold_slow_u", p.slow[O_COLD] * U));
                xs.push(("r_w_rec", 1.0 - p.trust_slow));
                xs.push(("mins", self.mins(3)));
                xs.push(("act_min", self.act_min[3]));
                const CB: [&str; NB] = ["cb0_u", "cb1_u", "cb2_u", "cb3_u", "cb4_u", "cb5_u", "cb6_u", "cb7_u", "cb8_u", "cb9_u", "cb10_u", "cb11_u"];
                for k in 0..NB {
                    xs.push((CB[k], by[k] * U));
                }
                xs.push(("cbias_u", bias * U));
                xs.push(("cother_u", other * U));
            }
            why_x.push(xs);
        }
        if why_x.is_empty() {
            return why_x;
        }
        let chosen = raws[pick];
        // MEASURING only (read by no choice): on the first offered option, the best walk to a place and to a block on offer
        // with their parts per minute, the places with an energy gain, the nearest of them, and the kind of walk chosen
        if !why_x.is_empty() {
            let mut xs: Vec<(&'static str, f64)> = vec![];
            let m = self.mins(ACT_GOTO);
            let (mut bp, mut bb): (Option<usize>, Option<usize>) = (None, None);
            let mut kp = 0.0;
            // walks: places from the offered options' end, then blocks (`n_opts` counts the places in)
            let n_off = n_off_kept;
            for i in n_off..raws.len() {
                if raws[i].part == PART_FRONTIER {
                    if bb.map_or(true, |b| vals[i] > vals[b]) {
                        bb = Some(i);
                    }
                } else {
                    kp += 1.0;
                    if bp.map_or(true, |b| vals[i] > vals[b]) {
                        bp = Some(i);
                    }
                }
            }
            xs.push(("wp_k", kp));
            // ARM F: the credit of the best walk to a place and to a block, with its own count and three weights; and
            // each kind's pooled record: count, windows closed, what follows (reserve, water) and the cold mean
            if self.way == 15 {
                for (nm, bi) in [("wp", bp), ("wb", bb)] {
                    if let Some(i) = bi {
                        if let Some(k) = Self::f_kind(&raws[i]) {
                            let (wo, wp, wg) = self.f_weights(preds[i].n, k);
                            let cr = self.f_credit(k, ACT_GOTO, &body);
                            let names: [&'static str; 5] = if nm == "wp" {
                                ["wp_fcr", "wp_kn", "wp_kwown", "wp_kwpool", "wp_kwgen"]
                            } else {
                                ["wb_fcr", "wb_kn", "wb_kwown", "wb_kwpool", "wb_kwgen"]
                            };
                            let vs = [cr, preds[i].n, wo, (1.0 - wo) * wp, wg];
                            for j in 0..5 {
                                xs.push((names[j], vs[j]));
                            }
                        }
                    }
                }
                const FK: [[&str; 5]; 4] = [
                    ["fk0_N", "fk0_fn", "fk0_fres_u", "fk0_fwat_u", "fk0_cold_u"],
                    ["fk1_N", "fk1_fn", "fk1_fres_u", "fk1_fwat_u", "fk1_cold_u"],
                    ["fk2_N", "fk2_fn", "fk2_fres_u", "fk2_fwat_u", "fk2_cold_u"],
                    ["fk3_N", "fk3_fn", "fk3_fres_u", "fk3_fwat_u", "fk3_cold_u"],
                ];
                for k in 0..4 {
                    let pl = &self.f_pool[k];
                    let vs = [pl.0, pl.2, pl.3[0] * 1e6, pl.3[1] * 1e6, pl.1[4] * 1e6];
                    for j in 0..5 {
                        xs.push((FK[k][j], vs[j]));
                    }
                }
            }
            if let Some(i) = bp {
                let (v0, op, pr) = split[i];
                xs.push(("wp_tot", vals[i]));
                xs.push(("wp_v0", v0 / m));
                xs.push(("wp_op", op / m));
                xs.push(("wp_pr", pr / m));
                xs.push(("wp_en", (self.places[raws[i].part as usize].en > 0.0) as u8 as f64));
                // the nine parts of its own guessed value (`WHY_NAMES` 0 to 8) per minute of a walk
                const WPT: [&str; 9] = ["wp_res", "wp_wat", "wp_dmg", "wp_tired", "wp_cold", "wp_chg", "wp_nov", "wp_fnov", "wp_dis"];
                let (_, _, t) = self.value_terms(&preds[i], &body, true);
                for k in 0..9 {
                    xs.push((WPT[k], t[k] / m));
                }
            }
            if let Some(i) = bb {
                let (v0, op, _) = split[i];
                xs.push(("wb_tot", vals[i]));
                xs.push(("wb_v0", v0 / m));
                xs.push(("wb_op", op / m));
            }
            let mut nen = 0.0;
            let mut near: Option<(usize, f64)> = None;
            for (pi, p) in self.places.iter().enumerate() {
                if p.en > 0.0 {
                    nen += 1.0;
                    let d = ((p.e - here.0) * (p.e - here.0) + (p.s - here.1) * (p.s - here.1)).sqrt();
                    if near.map_or(true, |b| d < b.1) {
                        near = Some((pi, d));
                    }
                }
            }
            xs.push(("pl_en_n", nen));
            if let Some((pi, d)) = near {
                let p = &self.places[pi];
                // positions are in blocks of 8 cells (inner senses 7 and 8)
                xs.push(("pl_near_cells", d * 8.0));
                xs.push(("pl_near_since", self.clock - p.seen));
                let su = self.s_units();
                let pr = su * (self.n(I_A_PROM) * self.water_w(body[1]) * p.wat * body[1].max(0.0) + self.n(I_A_PROM_E) * self.n(I_A_RES) * p.en / body[0].max(guard()));
                xs.push(("pl_near_pr", pr / m));
                if let Some(i) = (n_off..raws.len()).find(|&i| raws[i].is_place && raws[i].part != PART_FRONTIER && raws[i].part as usize == pi) {
                    xs.push(("pl_near_tot", vals[i]));
                }
            }
            if pick >= n_off {
                let k = if chosen.part == PART_FRONTIER {
                    3.0
                } else if self.places[chosen.part as usize].en > 0.0 {
                    1.0
                } else {
                    2.0
                };
                xs.push(("walk_kind", k));
            }
            if rule > 0 {
                xs.push(("rule", rule as f64));
            }
            // SHADOW: the best walk to a place and to a block with what followed added at full weight (per minute of a
            // walk), under one, two and four cells; and what followed alone for today's best walk of each kind
            const WPF: [&str; 3] = ["wpf1", "wpf2", "wpf4"];
            const WBF: [&str; 3] = ["wbf1", "wbf2", "wbf4"];
            const WPV: [&str; 3] = ["wpF1", "wpF2", "wpF4"];
            const WBV: [&str; 3] = ["wbF1", "wbF2", "wbF4"];
            for (j, &c) in [1usize, 2, 4].iter().enumerate() {
                let (mut tp, mut tb): (Option<f64>, Option<f64>) = (None, None);
                for i in n_off..raws.len() {
                    let fv = self.follow_price(&self.follow_read(&raws[i], c), &body) / m;
                    let t = vals[i] + fv;
                    if raws[i].part == PART_FRONTIER {
                        tb = Some(tb.map_or(t, |b: f64| b.max(t)));
                    } else {
                        tp = Some(tp.map_or(t, |b: f64| b.max(t)));
                    }
                    if Some(i) == bp {
                        xs.push((WPV[j], fv));
                    }
                    if Some(i) == bb {
                        xs.push((WBV[j], fv));
                    }
                }
                if let Some(t) = tp {
                    xs.push((WPF[j], t));
                }
                if let Some(t) = tb {
                    xs.push((WBF[j], t));
                }
            }
            // SHADOW, the record on one clock: for every option (offered, places, blocks) its one-clock worth; for each
            // belief variant (none; X +0.002 with 2, 5, 10 trials; X +0.001 with 5) the top option's kind (its act; 9 a walk to
            // a place, 10 a walk to unknown ground) and the best move-on's worth; the best rest's worth; whether the top with
            // no belief is the option picked; the best move-on's cell's own trials and reserve mean (no belief)
            const VARS: [(f64, f64); 5] = [(0.0, 0.0), (0.002, 2.0), (0.002, 5.0), (0.002, 10.0), (0.001, 5.0)];
            const OTOP: [&str; 5] = ["oc_top0", "oc_top1", "oc_top2", "oc_top3", "oc_top4"];
            const OMO: [&str; 5] = ["oc_mo0", "oc_mo1", "oc_mo2", "oc_mo3", "oc_mo4"];
            let w0: Vec<f64> = raws.iter().map(|x| self.clock_price(&self.clock_guess(x, None).0, &body)).collect();
            let kind_of = |i: usize| -> f64 {
                if raws[i].act == ACT_GOTO && raws[i].part == PART_FRONTIER {
                    10.0
                } else if raws[i].act == ACT_GOTO {
                    9.0
                } else {
                    raws[i].act as f64
                }
            };
            for (v, &(xr, k)) in VARS.iter().enumerate() {
                let mut top: Option<(f64, usize)> = None;
                let mut mo: Option<f64> = None;
                for i in 0..raws.len() {
                    let w = if raws[i].act == 2 && v > 0 { self.clock_price(&self.clock_guess(&raws[i], Some((xr, k))).0, &body) } else { w0[i] };
                    if raws[i].act == 2 {
                        mo = Some(mo.map_or(w, |b: f64| b.max(w)));
                    }
                    if top.map_or(true, |t| w > t.0) {
                        top = Some((w, i));
                    }
                }
                if let Some((_, i)) = top {
                    xs.push((OTOP[v], kind_of(i)));
                    if v == 0 {
                        xs.push(("oc_hit", (i == pick) as u8 as f64));
                        // the top option's slot: its closed windows over all cells (0: the guess was the animal's average hour)
                        let key = self.fkey(&raws[i]);
                        let n = match self.clock_rec.binary_search_by(|e| e.0.cmp(&key)) {
                            Ok(j) => self.clock_rec[j].1.iter().map(|c| c.0).sum::<f64>(),
                            Err(_) => 0.0,
                        };
                        xs.push(("oc_topn", n));
                        // when the top is a walk to a place: its own cell's windows, the places on offer, its worth's terms,
                        // the best rest's worth's terms, and the worth of the pooled walk to a remembered place
                        if raws[i].act == ACT_GOTO && raws[i].part != PART_FRONTIER {
                            let cell = Self::fcell(&raws[i]);
                            let own = match self.clock_rec.binary_search_by(|e| e.0.cmp(&key)) {
                                Ok(j) => self.clock_rec[j].1[cell].0,
                                Err(_) => 0.0,
                            };
                            xs.push(("oc_top_own", own));
                            let npl = raws.iter().filter(|x| x.act == ACT_GOTO && x.part != PART_FRONTIER).count();
                            xs.push(("oc_npl", npl as f64));
                            const TP: [&str; 5] = ["oc_tp_res", "oc_tp_wat", "oc_tp_dmg", "oc_tp_tired", "oc_tp_cold"];
                            const RP: [&str; 5] = ["oc_rp_res", "oc_rp_wat", "oc_rp_dmg", "oc_rp_tired", "oc_rp_cold"];
                            let tp = self.clock_parts(&self.clock_guess(&raws[i], None).0, &body);
                            for q in 0..5 {
                                xs.push((TP[q], tp[q]));
                            }
                            xs.push(("oc_tw", w0[i]));
                            let mut br: Option<usize> = None;
                            for r in 0..raws.len() {
                                if raws[r].act == 3 && br.map_or(true, |b| w0[r] > w0[b]) {
                                    br = Some(r);
                                }
                            }
                            if let Some(r) = br {
                                let rp = self.clock_parts(&self.clock_guess(&raws[r], None).0, &body);
                                for q in 0..5 {
                                    xs.push((RP[q], rp[q]));
                                }
                            }
                            xs.push(("oc_pool", self.clock_price(&self.clock_pooled_place(cell), &body)));
                        }
                    }
                }
                if let Some(m) = mo {
                    xs.push((OMO[v], m));
                }
            }
            let mut rest: Option<f64> = None;
            let mut bmo: Option<usize> = None;
            for i in 0..raws.len() {
                if raws[i].act == 3 {
                    rest = Some(rest.map_or(w0[i], |b: f64| b.max(w0[i])));
                }
                if raws[i].act == 2 && bmo.map_or(true, |b| w0[i] > w0[b]) {
                    bmo = Some(i);
                }
            }
            if let Some(r) = rest {
                xs.push(("oc_rest", r));
            }
            if let Some(i) = bmo {
                let (_, n, m) = self.clock_guess(&raws[i], None);
                xs.push(("oc_mon", n));
                xs.push(("oc_mores", m));
            }
            // MEASURING (the last two days of those that died of thirst): remembered places with a water share above 0,
            // and the nearest in cells (positions are in blocks of 8 cells)
            let mut wn = 0.0;
            let mut wnear: Option<f64> = None;
            for p in self.places.iter() {
                if p.wat > 0.0 {
                    wn += 1.0;
                    let d = ((p.e - here.0) * (p.e - here.0) + (p.s - here.1) * (p.s - here.1)).sqrt() * 8.0;
                    wnear = Some(wnear.map_or(d, |b: f64| b.min(d)));
                }
            }
            xs.push(("pw_n", wn));
            if let Some(d) = wnear {
                xs.push(("pw_near_cells", d));
            }
            // the best walk to a remembered place whose water share is above 0 (by today's total): whether it is the top of
            // the totals, its total and its parts per minute of a walk (water, reserve, tiredness, the place's promise)
            let mut ww: Option<usize> = None;
            for i in n_off..raws.len() {
                if raws[i].part != PART_FRONTIER && raws[i].pl[1] > 0.0 && ww.map_or(true, |b| vals[i] > vals[b]) {
                    ww = Some(i);
                }
            }
            if let Some(i) = ww {
                let (_, _, t) = self.value_terms(&preds[i], &body, true);
                xs.push(("ww_tot", vals[i]));
                xs.push(("ww_top", (vals[i] >= best) as u8 as f64));
                xs.push(("ww_wat", t[1] / m));
                xs.push(("ww_res", t[0] / m));
                xs.push(("ww_tired", t[3] / m));
                xs.push(("ww_pr", split[i].2 / m));
            }
            // the chosen option: its total, the pull to the untried (novelty plus optimism, per minute as the total is) and
            // the largest of its other terms
            xs.push(("ch_tot", vals[pick]));
            // how the pick was made: 0 by the totals (the reason code may still say 2 when the novelty bonus led), 1 a
            // fresh random pick, 2 a stretch repeat (arm k only)
            xs.push(("pick_rnd", pick_mark));
            // arm P (MEASURING only): the draw said pick with the bar on; options valued, kept, and dropped by act
            // (approach 0, retreat 1, move on 2, rest 3, strike 4, push 5, grip 6, take in 7, release 8, walk 9)
            if mk.pp_draw > 0.0 {
                xs.push(("pp_draw", mk.pp_draw));
                xs.push(("pp_all", raws.len() as f64));
                xs.push(("pp_kept", mk.pp_kept));
                const PPD: [&str; 10] = ["pp_d0", "pp_d1", "pp_d2", "pp_d3", "pp_d4", "pp_d5", "pp_d6", "pp_d7", "pp_d8", "pp_d9"];
                for (a, nm) in PPD.iter().enumerate() {
                    xs.push((nm, mk.pp_drop[a]));
                }
                let other: f64 = mk.pp_drop[10..].iter().sum();
                xs.push(("pp_dother", other));
            }
            // the chance of a random pick at this decision and arm T's two readings behind it (computed for every name)
            xs.push(("t_desp", desperate));
            xs.push(("t_rich", rich));
            xs.push(("t_chance", chance));
            let (pull, other) = if pick < n_off {
                let w = self.why[pick].1;
                let mut o = f64::MIN;
                for k in 0..NWHY {
                    if k != 6 && k != 9 {
                        o = o.max(w[k]);
                    }
                }
                (w[6] + w[9], o)
            } else {
                let (_, _, t) = self.value_terms(&preds[pick], &body, true);
                let mut o = split[pick].2 / m;
                for k in 0..9 {
                    if k != 6 {
                        o = o.max(t[k] / m);
                    }
                }
                (t[6] / m + split[pick].1 / m, o)
            };
            xs.push(("ch_pull", pull));
            xs.push(("ch_other", other));
            why_x[0].extend(xs);
        }
        why_x
    }

    /// Learn from what the last act did (and count it).
    fn after(&mut self, s: &Senses, o: &Outcome, meter: &mut Meter) {
        let prev = match self.prev {
            Some(p) => p,
            None => return,
        };
        let minutes = (o.minutes as f64).max(1.0);
        if self.learns() {
            let a = (prev.act as usize).min(NA - 1);
            self.act_n[a] += 1.0;
            self.act_min[a] += (minutes - self.act_min[a]) / self.act_n[a];
        }
        self.follow_step(&prev, o, minutes);
        self.clock_step(&prev, o, minutes);
        if self.way == 15 && self.learns() {
            self.f_step(&prev, o, minutes);
        }
        self.clock += minutes;
        let su = self.s_units();
        let th = self.sq(I_T_HOUR).max(1.0);
        let td = self.day();
        self.trace_eat += (minutes / th).min(1.0) * (o.need_change.first().copied().unwrap_or(0.0) * su / minutes - self.trace_eat);
        self.trace_dmg += (minutes / td).min(1.0) * (o.damage * td / minutes - self.trace_dmg);
        let (y, share_known) = Self::outcome_targets(o);
        // counts, for diagnosis only
        if prev.act == ACT_TAKEIN {
            self.block_tally(TK_TAKEIN, 1);
            if o.energy_in == 0.0 && o.water_in == 0.0 {
                self.block_tally(TK_NOTHING, 1);
            }
            if o.damage > 0.0 {
                self.block_tally(TK_HARM, 1);
            }
            let g = self.prev_guess;
            if o.energy_in > 0.0 {
                self.block_tally(TK_MEAL, 1);
                let e = self.err_units(g.blend_res - y[O_RES]);
                self.block_tally(TK_ERR_BLEND, e);
                if g.fast_n > 0.0 {
                    let ef = self.err_units(g.fast_res - y[O_RES]);
                    self.block_tally(TK_ERR_FAST, ef);
                    self.block_tally(TK_N_FAST, 1);
                    self.block_tally(TK_ERR_BLEND_FAST, e);
                }
            }
            if g.fast_n == 0.0 {
                self.block_tally(TK_FIRST, 1);
                let es = self.err_units(g.slow_res - y[O_RES]);
                let em = self.err_units(self.plain_mean - y[O_RES]);
                self.block_tally(TK_ERR_FIRST_SLOW, es);
                self.block_tally(TK_ERR_FIRST_MEAN, em);
            }
            self.plain_n += 1.0;
            self.plain_mean += (y[O_RES] - self.plain_mean) / self.plain_n;
        }
        self.block_tally(TK_ML, (o.water_in * 1000.0) as u64);
        self.block_tally(TK_KJ, o.energy_in as u64);
        if prev.act <= 2 || prev.act == ACT_GOTO {
            self.block_tally(TK_MOVE_MIN, minutes as u64);
        }
        let today = (self.clock / td) as u32;
        if today as f64 != self.day_alive {
            // BUILD PRINT (allowed while building, ruling of 29 Nov; to be removed before the hand-in): the day just
            // ended, from numbers the brain already holds; nothing here is read back
            let c = &self.dcount;
            if trace_on() {
                eprintln!(
                    "BRAINA day={} food={} nothing={} drinks={} kj={:.0} move={} foodwalk={} waterwalk={} frontier={} approach={} first_drink_min={:.0} res={:.4} wat={:.3} dec={} makes={} madeeat={} madekj={:.0} nmake={}",
                    self.day_alive, c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7], c[8], self.first_drink_min, s.needs.first().copied().unwrap_or(0.0), s.needs.get(1).copied().unwrap_or(0.0), self.decisions, c[9], c[10], c[11], self.makes.len()
                );
            }
            self.dcount = [0.0; 12];
            self.day_alive = today as f64;
            self.tally(T_ALIVE_DAY + today.min(999), 1);
        }
        // BUILD PRINT: every act that hurt the body, with what it was done with and to
        if o.damage > 0.0 && trace_on() {
            eprintln!(
                "BRAINA_HARM bid={} day={:.3} act={} part={} plen={:.3} holds={} hlook={} tlook={} has_t={} tk={} t={:?} dmg={:.4} level={:.4} dec={}",
                self.bid, self.clock / td, prev.act, prev.part, prev.plen, prev.holds, prev.hlook, prev.tlook, prev.has_t, prev.tk, prev.t, o.damage, s.needs.get(R_DMG).copied().unwrap_or(0.0), self.decisions
            );
        }
        // BUILD PRINT counters: food take-ins, those giving nothing, drinks, kJ in, minutes moving
        if prev.act == ACT_TAKEIN && o.water_in == 0.0 {
            self.dcount[0] += 1.0;
            if o.energy_in == 0.0 {
                self.dcount[1] += 1.0;
            }
        }
        if o.water_in > 0.0 {
            self.dcount[2] += 1.0;
            if self.first_drink_min < 0.0 {
                self.first_drink_min = self.clock;
                if trace_on() {
                    eprintln!("BRAINA_FIRSTDRINK min={:.0} dec={}", self.clock, self.decisions);
                }
            }
        }
        self.dcount[3] += o.energy_in;
        if prev.act <= 2 || prev.act == ACT_GOTO {
            self.dcount[4] += minutes;
        }
        let k = if prev.act == ACT_GOTO && prev.part == PART_FRONTIER {
            7
        } else if prev.act == ACT_GOTO && prev.pl[1] > 0.0 {
            6
        } else if prev.act == ACT_GOTO {
            5
        } else if prev.act == 0 {
            8
        } else {
            9
        };
        if k < 9 {
            self.dcount[k] += minutes;
        }
        // BUILD PRINT counters: take-ins of things an act of this animal made takeable, and their kJ
        if prev.act == ACT_TAKEIN && prev.tok != 0 && self.made.contains(&prev.tok) {
            self.dcount[10] += 1.0;
            self.dcount[11] += o.energy_in;
        }
        // what the act made takeable: things a take-in reaches now and did not reach before it (only after an act on a
        // thing that does not move the body, and not a take-in)
        if prev.has_t && prev.act >= 4 && prev.act <= 8 && prev.act != ACT_TAKEIN {
            let body_now = self.body(s);
            let now = self.takeables(s, &body_now);
            let fresh: Vec<(u64, u32, [f64; NT], u16)> = now.into_iter().filter(|e| !self.takeable.contains(&e.0)).collect();
            if !fresh.is_empty() {
                self.dcount[9] += 1.0;
                for e in fresh.iter() {
                    if !self.made.contains(&e.0) {
                        if self.made.len() >= 16 {
                            self.made.remove(0);
                        }
                        self.made.push(e.0);
                    }
                }
            }
            if self.learns() {
                let i = match self.make_find(prev.act, prev.part, prev.hlook, prev.tlook) {
                    Some(i) => Some(i),
                    None if self.makes.len() < NMAKE => {
                        self.makes.push(Make { act: prev.act, part: prev.part, hlook: prev.hlook, tlook: prev.tlook, tries: 0.0, outs: vec![] });
                        Some(self.makes.len() - 1)
                    }
                    None => None,
                };
                if let Some(i) = i {
                    let m = &mut self.makes[i];
                    m.tries += 1.0;
                    let mut seen: Vec<u32> = vec![];
                    for e in fresh.iter() {
                        if seen.contains(&e.1) {
                            continue;
                        }
                        seen.push(e.1);
                        match m.outs.iter().position(|o| o.0 == e.1) {
                            Some(j) => {
                                m.outs[j].1 += 1.0;
                                m.outs[j].2 = e.2;
                                m.outs[j].3 = e.3;
                            }
                            None if m.outs.len() < NMO => m.outs.push((e.1, 1.0, e.2, e.3)),
                            None => {}
                        }
                    }
                }
            }
        }
        if o.water_in > 0.0 {
            self.block_tally(TK_DRINK, 1);
            if !self.drank {
                self.drank = true;
                self.tally(T_FIRST_DRINK + today.min(999), 1);
            }
            if today as f64 != self.day_drank {
                self.day_drank = today as f64;
                self.tally(T_DRANK_DAY + today.min(999), 1);
            }
        }
        if !self.learning {
            return;
        }
        // brain-a-n, frozen: the count the pull to try what is new reads goes on, one for each act done, by its key
        if self.frozen && self.way == 3 {
            let key = prev.key();
            let n0 = match self.find(key) {
                Ok(i) => self.mem[i].n,
                Err(_) => 0.0,
            };
            let cur = self.nov_n(key, n0);
            match self.nov.binary_search_by(|e| e.0.cmp(&key)) {
                Ok(i) => self.nov[i].1 = cur + 1.0,
                Err(i) => self.nov.insert(i, (key, cur + 1.0)),
            }
        }
        if self.learns() {
            // MEASURING only: the shadow of the plain record (read by no choice)
            let key = prev.key();
            let at = match self.shadow.binary_search_by(|e| e.0.cmp(&key)) {
                Ok(i) => i,
                Err(i) => {
                    self.shadow.insert(i, (key, 0.0, [0.0; 3]));
                    i
                }
            };
            let sh = &mut self.shadow[at];
            sh.1 += 1.0;
            for c in 0..3 {
                sh.2[c] += (y[c] - sh.2[c]) / sh.1;
            }
            let slow = self.predict(&prev, meter).slow;
            let mut resid = [0.0; NI];
            for j in 0..NI {
                resid[j] = y[j] - slow[j];
            }
            // brain-a-rec: the memory learns the outcome itself (its slope on the store level, its spread and the surprise
            // that cuts its count back are then all on the plain outcome, measured against the record)
            let learnt = if self.keeps_record() { y } else { resid };
            self.learn_fast_next(prev.key(), &learnt, share_known, &levels(&prev.b));
            // TWIN CHECK only (measuring): this key's learning, with the gap at its last offer just before it
            if let Some(t) = self.twin.as_mut() {
                t.learned(prev.key());
            }
            // ARM F only: the kind's pooled record learns the five readings' changes at the usual rate, never cut back
            if self.way == 15 {
                if let Some(k) = Self::f_kind(&prev) {
                    let floor = 1.0 / self.sq(I_FLOOR_ROOT).max(1.0);
                    let p = &mut self.f_pool[k];
                    p.0 += 1.0;
                    let r = (1.0 / p.0).max(floor);
                    for j in 0..5 {
                        p.1[j] += r * (y[j] - p.1[j]);
                    }
                }
            }
            let mut t = [0.0; NO];
            let mut mask = [false; NO];
            for j in 0..NI {
                t[j] = y[j];
                mask[j] = j != O_SHARE || share_known;
            }
            self.learn_slow(&prev, &t, &mask, meter);
        }
        if !self.writes_places() {
            return;
        }
        // a place is written when the act brought a gain worth more than W_PLACE
        let g = guard();
        let mr = prev.b[0].max(g);
        let mw = (self.n(I_L_WAT) - prev.b[1]).max(g);
        let gain_w = (-y[O_WAT]).max(0.0);
        let gain_e = y[O_RES].max(0.0);
        let worth = su * (self.n(I_A_RES) * gain_e / mr + self.n(I_A_WAT) * gain_w / mw);
        if !prev.is_place {
            let frac = (gain_w / prev.b[1].max(g)).min(1.0);
            self.remember_place(s, frac, gain_e, worth);
        } else if prev.part != PART_FRONTIER && (prev.part as usize) < self.places.len() {
            // a walk that reached a place (within half a block) halves what it promises; a gain there raises it again
            let e = s.inner.get(IN_EAST).copied().unwrap_or(0.0);
            let so = s.inner.get(IN_SOUTH).copied().unwrap_or(0.0);
            let p = &mut self.places[prev.part as usize];
            if (p.e - e).abs().max((p.s - so).abs()) <= 0.5 {
                p.wat *= 0.5;
                p.en *= 0.5;
            }
        }
        if !self.learns() {
            return;
        }
        let striking = gain_w > 0.0 || gain_e > 0.0 || y[O_DMG] > 0.0 || o.target_changed;
        self.push_moment(Moment { opt: prev, y, share_known, has_next: false, next: Raw::empty(), minutes }, striking);
    }
}

impl Mind for BrainA {
    fn name(&self) -> &'static str {
        match self.way {
            1 => NAME_PF,
            2 => NAME_PVF,
            3 => NAME_N,
            4 => NAME_REC,
            5 => NAME_REC_M,
            6 => NAME_REC_P,
            7 => NAME_REC_MP,
            8 => NAME_REC_S,
            9 => NAME_REC_K,
            10 => NAME_REC_I,
            11 => NAME_REC_T,
            12 => NAME_REC_W,
            13 => NAME_REC_P2,
            14 => NAME_REC_J,
            15 => NAME_REC_F,
            16 => NAME_REC_C,
            _ => NAME,
        }
    }

    fn decide(&mut self, s: &Senses, last: Option<&Outcome>, d: &Draws, meter: &mut Meter) -> Choice {
        self.decisions += 1;
        // arm M (a reading): the different records made by the brain's minute of 40 and 80 days (before this decision's
        // learning)
        if self.count_records {
            for (j, dd) in [40.0f64, 80.0].iter().enumerate() {
                if self.made_at[j].is_none() && self.clock >= dd * crate::world::DAY as f64 {
                    self.made_at[j] = Some(self.shadow.len());
                }
            }
        }
        self.block_tally(TK_DECISIONS, 1);
        // BUILD PRINT label (read by nothing but the prints)
        if self.bid == 0.0 {
            self.bid = (d.u(987_654) % 1_000_000) as f64 + 1.0;
        }
        // the longest bare reach among the parts that can move
        for o in s.options.iter() {
            if let Some(p) = o.part.as_ref() {
                if p.mover > 0.0 {
                    let r = p.len + self.n(I_R_EXTRA);
                    if r > self.bare_max {
                        self.bare_max = r;
                    }
                }
                if o.act == ACT_TAKEIN && p.lined {
                    self.taker = Some((p.index, p.len, p.mover));
                }
            }
        }
        let prev_minutes = last.map_or(1.0, |o| (o.minutes as f64).max(1.0));
        let had_prev = self.prev.is_some() && last.is_some();
        // MEASURING only: what came back from the last act, for `explain`
        self.last_out = last.map(|o| (o.need_change.get(R_DMG).copied().unwrap_or(0.0), o.need_change.get(R_COLD).copied().unwrap_or(0.0), o.minutes as f64));
        self.last_cut = None;
        if let (Some(o), Some(p)) = (last, self.prev.as_ref()) {
            if p.act == ACT_TAKEIN && p.has_t && o.energy_in > 0.0 && p.t[2] > self.wmax_paid {
                self.wmax_paid = p.t[2];
            }
        }
        if let Some(o) = last {
            self.after(s, o, meter);
        } else {
            self.pending = None;
        }
        // the options: what the body offers, and walks to remembered places
        let body = self.body(s);
        let here = (s.inner.get(IN_EAST).copied().unwrap_or(0.0), s.inner.get(IN_SOUTH).copied().unwrap_or(0.0));
        let mut raws: Vec<Raw> = Vec::with_capacity(s.options.len() + self.places.len());
        let mut which: Vec<Which> = Vec::with_capacity(raws.capacity());
        for oi in 0..s.options.len() {
            raws.push(self.raw_option(s, oi, &body));
            which.push(Which::Option(oi));
        }
        for pi in 0..self.places.len() {
            let p = &self.places[pi];
            let (de, ds) = (p.e - here.0, p.s - here.1);
            if de.abs().max(ds.abs()) > 0.5 {
                raws.push(self.raw_place(pi, here, &body));
                which.push(Which::GoTo(de, ds));
            }
        }
        // the block it stands in is met (and by day, when it sees farther than a block, the eight around it); walks two
        // blocks out in the eight directions are offered, each worth the optimism of the block it aims at
        let (bx, by) = (floor_i(here.0), floor_i(here.1));
        if let Some((ax, ay)) = self.aim.take() {
            if self.writes_visits() {
                self.visit(ax, ay, 1.0);
            }
        }
        if self.writes_visits() {
            self.visit(bx, by, 1.0);
            if body[5] > 0.5 {
                for (dx, dy) in [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)] {
                    self.visit(bx + dx, by + dy, 0.5);
                }
            }
        }
        // MEASURING only: the places stood at now (read by no choice)
        let clock_now = self.clock;
        for p in self.places.iter_mut() {
            if (p.e - here.0).abs().max((p.s - here.1).abs()) <= 0.5 {
                p.seen = clock_now;
            }
        }
        let n_opts = raws.len();
        let mut met: Vec<f64> = vec![0.0; n_opts];
        let mut aims: Vec<(i32, i32)> = vec![];
        let fr = (self.n(I_FRONT) + 0.5).max(0.0) as i32;
        let dirs: [(i32, i32); 8] = [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)];
        for &(ux, uy) in dirs.iter().take(if fr > 0 { 8 } else { 0 }) {
            let (dx, dy) = (ux * fr, uy * fr);
            let (tx, ty) = (bx + dx, by + dy);
            let (de, ds) = (tx as f64 + 0.5 - here.0, ty as f64 + 0.5 - here.1);
            let mut x = Raw::empty();
            x.act = ACT_GOTO;
            x.part = PART_FRONTIER;
            x.tlook = LOOK_PLACE;
            x.b = body;
            x.is_place = true;
            x.pl = [(de * de + ds * ds).sqrt(), 0.0, 0.0];
            raws.push(x);
            which.push(Which::GoTo(de, ds));
            met.push(self.visits(tx, ty));
            aims.push((tx, ty));
        }
        let drive = self.drive(&body);
        // value every option; ties broken by a seeded draw; with chance EPS^2 an option drawn at random
        let mut best = f64::MIN;
        let mut ties: Vec<usize> = vec![];
        let mut preds: Vec<Pred> = Vec::with_capacity(raws.len());
        let mut parts_of: Vec<[f64; 3]> = Vec::with_capacity(raws.len());
        let mut vals: Vec<f64> = Vec::with_capacity(raws.len());
        let mut split: Vec<(f64, f64, f64)> = Vec::with_capacity(raws.len());
        // ARM W only (way 12): what it watched. Each perceived animal's last strike, push, grip, take-in or release (the
        // doing block): a new act when the minute it began (now less the block's minutes) differs from the one kept; it
        // counts once, when it is seen to have changed or fed and its thing's look is known
        if self.way == 12 {
            let now = self.clock;
            for th in s.things.iter() {
                let wb = match th.doing.as_ref() {
                    Some(wb) => wb,
                    None => continue,
                };
                let act = match wb.act {
                    Some(a) => a,
                    None => continue,
                };
                if wb.minutes < 0.0 {
                    continue;
                }
                let began = now - wb.minutes;
                let at = self.w_track.iter().position(|e| e.0 == th.token);
                let fresh = match at {
                    Some(k) => (self.w_track[k].1 - began).abs() > 0.5,
                    None => true,
                };
                if fresh {
                    match at {
                        Some(k) => self.w_track[k] = (th.token, began, false),
                        None => self.w_track.push((th.token, began, false)),
                    }
                }
                let k = self.w_track.iter().position(|e| e.0 == th.token).unwrap_or(0);
                let hit = wb.fed == Some(true) || wb.changed == Some(true);
                if hit && !self.w_track[k].2 && wb.target[P_COLOUR] >= 0.0 && wb.target[P_SMELL] >= 0.0 {
                    self.w_track[k].2 = true;
                    self.w_n += 1;
                    let look = look_of(&wb.target);
                    match self.w_seen.iter().position(|e| e.0 == look && e.1 == act) {
                        Some(j) => self.w_seen[j].2 = (self.w_seen[j].2 + 1.0).min(3.0),
                        None => self.w_seen.push((look, act, 1.0)),
                    }
                }
            }
        }
        // what `explain` reports: for each offered option its parts (`WHY_NAMES`), count and source; read by nothing else
        self.why.clear();
        if crate::world::open_on() {
            let key = self as *const Self as usize;
            OPEN_MEAS.with(|m| m.borrow_mut().entry(key).or_default().clear());
        }
        let mut m_opts: Vec<(f64, f64, f64, Option<(f64, [f64; NB], f64, f64)>)> = Vec::with_capacity(s.options.len());
        for (i, x) in raws.iter().enumerate() {
            let p = self.predict(x, meter);
            // arm M1: a record read for a guess at a decision where its act is on offer is touched (reading makes none)
            if self.forget_oldest && i < s.options.len() {
                if let Ok(j) = self.find(x.key()) {
                    self.mem[j].touched = self.clock;
                }
            }
            let (v0, parts, vt) = self.value_terms(&p, &body, x.is_place);
            // ARM W only: the pull of what was watched, W^2 x (seen / 3) x the drive / (1 + n)^2, added to the optimism
            let w_seen = if i < s.options.len() && x.has_t {
                self.w_seen.iter().find(|e| e.0 == x.tlook && e.1 == x.act).map_or(0.0, |e| e.2)
            } else {
                0.0
            };
            let w_pull = if self.way == 12 && w_seen > 0.0 {
                let dn = 1.0 + p.n;
                self.sq(I_W) * (w_seen / 3.0) * drive / (dn * dn)
            } else {
                0.0
            };
            let op = self.optimism(if i < n_opts { p.nn } else { met[i] }, drive);
            let op = if w_pull != 0.0 { op + w_pull } else { op };
            let mut v = (v0 + op) / self.mins(x.act);
            let mut why = [0.0f64; NWHY];
            why[..9].copy_from_slice(&vt);
            why[9] = op;
            let mut why_div = self.mins(x.act);
            // an approach is worth, besides the walk, the take-in it makes possible: the same guess asked of a take-in on
            // that thing by the part that takes in, once beside it (one step of looking ahead with the learned guess)
            let a_look = self.n(I_A_LOOK);
            if x.act == 0 && x.has_t && a_look > 0.0 {
                if let Some((pi, plen, pmover)) = self.taker {
                    let mut h = *x;
                    h.act = ACT_TAKEIN;
                    h.part = pi;
                    h.plen = plen;
                    h.pmover = pmover;
                    h.plined = true;
                    h.holds = false;
                    h.hlook = LOOK_NONE;
                    h.t[0] = x.t[0] + self.bare_max - (plen + self.n(I_R_EXTRA));
                    h.t[9] = 1.0;
                    let ph = self.predict(&h, meter);
                    let (vh, _) = self.value(&ph, &body, false);
                    let oh = self.optimism(ph.nn, drive);
                    if vh + oh > 0.0 {
                        v = (v0 + op + a_look * (vh + oh)) / (self.mins(0) + a_look * self.mins(ACT_TAKEIN));
                        why[10] = a_look * (vh + oh);
                        why_div = self.mins(0) + a_look * self.mins(ACT_TAKEIN);
                    }
                }
            }
            // an act on a thing is worth, besides its own outcome, the take-in of what it was seen to make takeable: for each
            // look it made, the share of tries that made it times the guess for a take-in on a thing of that look, once beside
            // it (one step of looking ahead through what the act does to the world, learned in this life)
            let a_make = self.n(I_A_MAKE);
            if i < n_opts && a_make > 0.0 && x.has_t && x.act >= 4 && x.act <= 8 && x.act != ACT_TAKEIN {
                if let (Some(mi), Some((pi, plen, pmover))) = (self.make_find(x.act, x.part, x.hlook, x.tlook), self.taker) {
                    let m = &self.makes[mi];
                    let mut e = 0.0f64;
                    for &(lk, c, tt, tk) in m.outs.iter() {
                        let mut h = Raw::empty();
                        h.act = ACT_TAKEIN;
                        h.part = pi;
                        h.plen = plen;
                        h.pmover = pmover;
                        h.plined = true;
                        h.has_t = true;
                        h.tlook = lk;
                        h.t = tt;
                        h.t[9] = 1.0;
                        h.tk = tk;
                        h.b = body;
                        let ph = self.predict(&h, meter);
                        let (vh, _) = self.value(&ph, &body, false);
                        let oh = self.optimism(ph.nn, drive);
                        e = e.max(c / (m.tries + 1.0) * (vh + oh));
                    }
                    if e > 0.0 {
                        v = (v * self.mins(x.act) + a_make * e) / (self.mins(x.act) + a_make * (self.mins(0) + self.mins(ACT_TAKEIN)));
                        why[11] = a_make * e;
                        why_div = self.mins(x.act) + a_make * (self.mins(0) + self.mins(ACT_TAKEIN));
                    }
                }
            }
            // a remembered place is worth what it promises, valued as any gain is
            let mut pr = 0.0;
            if x.is_place && x.part != PART_FRONTIER {
                let su = self.s_units();
                let g = guard();
                pr = su * (self.n(I_A_PROM) * self.water_w(body[1]) * x.pl[1] + self.n(I_A_PROM_E) * self.n(I_A_RES) * x.pl[2] / body[0].max(g));
                v += pr / self.mins(ACT_GOTO);
            }
            // ARM F only: the credit of what follows this kind over what follows rest (a value a minute)
            if self.way == 15 {
                if let Some(k) = Self::f_kind(x) {
                    let f_cr = self.f_credit(k, x.act, &body);
                    if f_cr != 0.0 {
                        v += f_cr;
                    }
                }
            }
            if i < s.options.len() {
                // where the guess came from: the fast memory when it has met this key, else the slow part when it guesses
                // anything for it, else the inborn optimism and novelty alone
                let source = if p.n > 0.0 {
                    3
                } else if p.slow.iter().any(|&y| y != 0.0) {
                    2
                } else if op > 0.0 || vt[6] > 0.0 {
                    1
                } else {
                    0
                };
                for k in why.iter_mut() {
                    *k /= why_div.max(guard());
                }
                self.why.push((v, why, p.n, source));
                // MEASURING only (opening print, read by no choice): the record's count and guesses for this option
                // (reserve, damage, and the four learned later changes, x 1e6 but novelty as valued), and its total
                // recounted with A_F at 0, 0.25, 1 and 4 (`total_at_af`); v_now is the total as chosen by
                if crate::world::open_on() {
                    const U6: f64 = 1_000_000.0;
                    let mut row: Vec<(&'static str, f64)> = vec![
                        ("o_n", p.n),
                        ("o_res_u", p.blend[O_RES] * U6),
                        ("o_dmg_u", p.blend[O_DMG] * U6),
                        ("o_fres_u", p.blend[O_FRES] * U6),
                        ("o_fwat_u", p.blend[O_FWAT] * U6),
                        ("o_fdmg_u", p.blend[O_FDMG] * U6),
                        ("o_fnov", p.blend[O_FNOV]),
                        ("v_now", v),
                    ];
                    for (nm, a) in [("v_af0", 0.0), ("v_af025", 0.25), ("v_af1", 1.0), ("v_af4", 4.0)] {
                        row.push((nm, self.total_at_af(x, &p, &body, op, drive, i < n_opts, a)));
                    }
                    // F6: the guess of damage's widening (trust in the slow part x its spread, x 1e6), the weight the
                    // total gives the guessed damage (s x A_DMG / max(L_DMG - damage, guard) / the act's minutes: the
                    // total moves by minus this times a change of the guess, for an act with no look-ahead added), and
                    // the part of the option's key
                    let su = self.s_units();
                    let md = (self.n(I_L_DMG) - body[2]).max(guard());
                    row.push(("o_wid_u", p.trust_slow * p.spread[O_DMG] * U6));
                    row.push(("o_wd", su * self.n(I_A_DMG) / md / self.mins(x.act)));
                    row.push(("o_part", x.part as f64));
                    // F8: kept at every decision (not o_ names): a take-in's reach gap (the make test reads "reaches" as
                    // gap <= 0); for an act on a thing that the make test follows (strike, push, grip, release) its key
                    // (part, held look, target look) and its make record (found, tries, looks kept, their counts, e)
                    if x.act == ACT_TAKEIN && x.has_t {
                        row.push(("m_gap", x.t[0]));
                    }
                    if x.has_t && x.act >= 4 && x.act <= 8 && x.act != ACT_TAKEIN {
                        let (found, tries, nout, csum, e) = self.make_meas(x, &body, drive);
                        row.push(("m_part", x.part as f64));
                        row.push(("m_hlook", x.hlook as f64));
                        row.push(("m_tlook", x.tlook as f64));
                        row.push(("m_found", if found { 1.0 } else { 0.0 }));
                        row.push(("m_tries", tries));
                        row.push(("m_nout", nout));
                        row.push(("m_csum", csum));
                        row.push(("m_e", e));
                    }
                    let key = self as *const Self as usize;
                    OPEN_MEAS.with(|m| m.borrow_mut().entry(key).or_default().push(row));
                }
                // MEASURING only (read by no choice): what `explain` needs to name its numbers for this option, which it
                // makes when asked (`measure_terms`); the two guesses for a rest are taken now, before this decision's
                // learning changes the slow part (their own meter, so the cost count is as before)
                let a3 = if x.act == 3 {
                    let mut m2 = Meter::default();
                    let mut x0 = *x;
                    x0.b[3] = 0.0;
                    let p0 = self.predict(&x0, &mut m2);
                    let (by, bias, other) = self.slow_by_input(x, O_COLD);
                    Some((p0.blend[O_COLD], by, bias, other))
                } else {
                    None
                };
                m_opts.push((w_seen, w_pull, why_div, a3));
            }
            split.push((v0, op, pr));
            preds.push(p);
            parts_of.push(parts);
            vals.push(v);
            if v > best {
                best = v;
                ties.clear();
                ties.push(i);
            } else if v == best {
                ties.push(i);
            }
        }
        let mut kind = 1u8;
        // the chance of a random pick: (line 17)^2; ARM T only (way 11): plus ED^2 x desperate + ER^2 x rich, at most a half
        let need = body[1].min(1.0).max((1.0 - body[0]).max(0.0));
        let desperate = ((need - 0.5) / 0.5).max(0.0).min(1.0);
        let rich = (body[0] - 1.0).max(0.0).min(1.0);
        let chance = if self.way == 11 { (self.sq(I_EPS_ROOT) + self.sq(I_ED) * desperate + self.sq(I_ER) * rich).min(0.5) } else { self.sq(I_EPS_ROOT) };
        // MEASURING only (read by no choice): 0 the pick led by the totals, 1 a fresh random pick, 2 a stretch repeat
        let mut pick_mark = 0.0f64;
        // ARM K only (way 9): a running stretch takes an option with the picked option's memory key if one is offered
        // (one of them by the brain's own draw if several); with none offered the stretch ends and the brain chooses
        let mut repeat: Option<usize> = None;
        if self.way == 9 {
            if let Some((key, left, len)) = self.stretch {
                let same: Vec<usize> = (0..raws.len()).filter(|&i| raws[i].key() == key).collect();
                if left > 0 && !same.is_empty() {
                    repeat = Some(if same.len() > 1 { same[d.below(DRAW_STRETCH_TIE, same.len())] } else { same[0] });
                    if left == 1 {
                        self.block_tally(TK_STRETCH_N, 1);
                        self.block_tally(TK_STRETCH_SUM, (len + 1) as u64);
                        self.stretch = None;
                    } else {
                        self.stretch = Some((key, left - 1, len + 1));
                    }
                } else {
                    self.block_tally(TK_STRETCH_N, 1);
                    self.block_tally(TK_STRETCH_SUM, len as u64);
                    self.stretch = None;
                }
            }
        }
        // ARM P only (`--pick-harm H`): the options a random pick may take, in option order (None: every valued option)
        let mut pp_keep: Option<Vec<usize>> = None;
        let (mut pp_draw, mut pp_kept, mut pp_drop) = (0.0f64, 0.0f64, [0.0f64; NA]);
        let mut pick = if let Some(r) = repeat {
            kind = 2;
            pick_mark = 2.0;
            self.block_tally(TK_REPEAT, 1);
            r
        } else if self.learning && d.f(0) < chance && {
            if let Some(h) = self.pick_harm {
                let k: Vec<usize> = (0..raws.len()).filter(|&i| preds[i].blend[O_DMG] <= h).collect();
                pp_draw = 1.0;
                pp_kept = k.len() as f64;
                for i in 0..raws.len() {
                    if preds[i].blend[O_DMG] > h {
                        pp_drop[(raws[i].act as usize).min(NA - 1)] += 1.0;
                    }
                }
                pp_keep = Some(k);
            }
            // with none kept there is no random pick: the highest sum, as if the draw had said no
            pp_keep.as_ref().map_or(true, |k| !k.is_empty())
        } {
            kind = 2;
            pick_mark = 1.0;
            self.block_tally(TK_RANDOM, 1);
            // the same draw call over the kept options' count, indexed into them in option order (all kept: today's pick)
            let p = match &pp_keep {
                None => d.below(1, raws.len()),
                Some(k) => k[d.below(1, k.len())],
            };
            if self.way == 9 {
                // the stretch length: the whole part of 1/u, at most LMAX
                let u = d.f(DRAW_STRETCH);
                let l = if u * (LMAX as f64) <= 1.0 { LMAX } else { (1.0 / u) as u32 };
                if l <= 1 {
                    self.block_tally(TK_STRETCH_N, 1);
                    self.block_tally(TK_STRETCH_SUM, 1);
                } else {
                    self.stretch = Some((raws[p].key(), l - 1, 1));
                }
            }
            p
        } else if ties.len() > 1 {
            ties[d.below(2, ties.len())]
        } else {
            ties.first().copied().unwrap_or(0)
        };
        // DIAGNOSTIC ARMS only (ways 5 to 7): the hand rule overrides the pick; everything else is brain-a-rec's
        let mut rule = 0u8;
        if self.way >= 5 && self.way <= 7 {
            if let Some((k, oi)) = self.hand_rule(s, &body, &vals) {
                pick = oi;
                rule = k;
            }
        }
        // DIAGNOSTIC ARM S only (way 8): the brain's own rest, in the light with the fullness reading under a half, becomes
        // the move-on option (the best valued if several); with none offered the rest stands (`rule` 4, counted)
        if self.way == 8 && pick < s.options.len() && raws[pick].act == 3 && body[5] > 0.5 && body[4] < 0.5 {
            let mut best: Option<usize> = None;
            for (oi, o) in s.options.iter().enumerate() {
                if o.act == 2 && best.map_or(true, |b| vals[oi] > vals[b]) {
                    best = Some(oi);
                }
            }
            match best {
                Some(oi) => {
                    pick = oi;
                    rule = 3;
                }
                None => rule = 4,
            }
        }
        // TWIN CHECK only: a shadow takes the option the driving brain chose (the same option of the same senses, or the
        // walk with the same offset); where it has no such option it keeps its own pick and the miss is counted
        if let Some(f) = self.forced.take() {
            match which.iter().position(|w| *w == f) {
                Some(j) => pick = j,
                None => self.forced_miss += 1,
            }
        }
        let chosen = raws[pick];
        let pc = preds[pick];
        // BUILD PRINT (allowed while building, ruling of 29 Nov; removed before the hand-in): a chosen walk is not one of the
        // offered options, so `explain` cannot speak of it; its value's parts per minute of a walk, read by nothing else
        if pick >= s.options.len() && trace_on() {
            let (v0, op, pr) = split[pick];
            let m = self.mins(ACT_GOTO);
            eprintln!(
                "BRAINA_WALK bid={} dec={} min={:.0} day={:.3} total={:.4} pred={:.4} opt={:.4} prom={:.4} frontier={} dist={:.3} res={:.4} wat={:.4}",
                self.bid, self.decisions, self.clock, self.clock / self.day(), vals[pick], v0 / m, op / m, pr / m, (chosen.part == PART_FRONTIER) as u8, chosen.pl[0], body[0], body[1]
            );
        }
        // counts for diagnosis: thirsty with a water place remembered
        if body[1] > 0.5 {
            let mut wbest: Option<usize> = None;
            for i in 0..raws.len() {
                if raws[i].is_place && raws[i].part != PART_FRONTIER && raws[i].pl[1] > 0.0 && wbest.map_or(true, |b| vals[i] > vals[b]) {
                    wbest = Some(i);
                }
            }
            self.block_tally(TK_THIRSTY, 1);
            if let Some(b) = wbest {
                self.block_tally(TK_THIRSTY_WPLACE, 1);
                if pick == b {
                    self.block_tally(TK_THIRSTY_WENT, 1);
                }
                self.block_tally(TK_THIRSTY_GAP, (vals[pick] - vals[b]).max(0.0) as u64);
                self.block_tally(TK_THIRSTY_WVAL, vals[b].max(0.0) as u64);
                self.block_tally(TK_THIRSTY_WDIST, (raws[b].pl[0] * 10.0) as u64);
                if pick != b {
                    let c = &raws[pick];
                    let k = if c.is_place && c.part == PART_FRONTIER {
                        TK_TH_FRONTIER
                    } else if c.is_place {
                        TK_TH_PLACE
                    } else if c.act == 0 {
                        TK_TH_APPROACH
                    } else if c.act == ACT_TAKEIN {
                        TK_TH_TAKEIN
                    } else {
                        TK_TH_OTHER
                    };
                    self.block_tally(k, 1);
                    let (v0, op, pr) = split[pick];
                    self.block_tally(TK_TH_V0, v0.max(0.0) as u64);
                    self.block_tally(TK_TH_V0NEG, (-v0).max(0.0) as u64);
                    self.block_tally(TK_TH_OPT, op.max(0.0) as u64);
                    self.block_tally(TK_TH_PROM, pr.max(0.0) as u64);
                }
            }
        }
        // the reason: the reading whose weighted predicted change counts most
        let parts = parts_of[pick];
        let mut need = 0usize;
        for k in 1..3 {
            if parts[k].abs() > parts[need].abs() {
                need = k;
            }
        }
        if self.bonus(pc.nn) > parts[need].abs() {
            kind = 2;
        }
        // learn the step before toward what this option promises
        if self.learns() && had_prev {
            if let Some(prev) = self.prev {
                let ft = self.future_target(&chosen, prev_minutes, meter);
                self.learn_future(&prev, &ft, true, meter);
            }
            if let Some((h, k)) = self.pending.take() {
                if k < self.store[h].len() {
                    self.store[h][k].has_next = true;
                    self.store[h][k].next = chosen;
                }
            }
            self.replay(d, meter);
        }
        self.block_tally(TK_WATER_SUM, (body[1].max(0.0) * 1000.0) as u64);
        match chosen.act {
            ACT_GOTO if chosen.part == PART_FRONTIER => self.block_tally(TK_FRONTIER, 1),
            ACT_GOTO => {
                self.block_tally(TK_GOTO, 1);
                self.block_tally(if chosen.pl[1] > 0.0 { TK_GO_WATER } else { TK_GO_FOOD }, 1);
                self.block_tally(TK_GO_DIST, (chosen.pl[0] * 10.0) as u64);
                let (_, op, pr) = split[pick];
                self.block_tally(TK_GO_PROM, pr.max(0.0) as u64);
                self.block_tally(TK_GO_V, vals[pick].max(0.0) as u64);
                self.block_tally(TK_GO_OPT, op.max(0.0) as u64);
                self.block_tally(TK_GO_RES, parts[0].max(0.0) as u64);
                self.block_tally(TK_GO_WAT, parts[1].max(0.0) as u64);
                self.block_tally(TK_GO_BONUS, self.bonus(pc.n) as u64);
            }
            0 => self.block_tally(TK_APPROACH, 1),
            2 => self.block_tally(TK_MOVEON, 1),
            3 => self.block_tally(TK_REST, 1),
            _ => {}
        }
        if pick >= n_opts {
            self.aim = Some(aims[pick - n_opts]);
        }
        // the things a take-in reaches at this decision, to see afterwards what the chosen act made takeable
        let mut tk_now: Vec<u64> = vec![];
        for x in raws.iter().take(n_opts) {
            if x.act == ACT_TAKEIN && x.has_t && x.tok != 0 && x.t[0] <= 0.0 && !tk_now.contains(&x.tok) {
                tk_now.push(x.tok);
            }
        }
        self.takeable = tk_now;
        self.prev = Some(chosen);
        self.prev_guess =Guess { blend_res: pc.blend[O_RES], slow_res: pc.slow[O_RES], fast_res: pc.fast[O_RES], fast_n: pc.n };
        let mut ctx = [0.0f64, 0.0f64];
        for p in preds.iter().take(s.options.len()) {
            ctx[0] = ctx[0].max(-p.blend[O_WAT]);
            ctx[1] = ctx[1].max(p.blend[O_RES]);
        }
        self.ctx = ctx;
        // MEASURING only: kept for `explain`
        let strength = vals[pick];
        self.meas = Measured { raws, preds, vals, split, body, here, n_off: s.options.len(), pick, rule, best, pick_mark, desperate, rich, chance, opts: m_opts, pp_draw, pp_kept, pp_drop };
        // TWIN CHECK only: the shadow decides on the same senses, outcome and draws (its own meter, so this brain's cost
        // count is as without it), told to take this brain's choice; then the gaps of the offered options are booked
        if let Some(mut t) = self.twin.take() {
            t.b.forced = Some(which[pick]);
            let mut m2 = Meter::default();
            let _ = t.b.decide(s, last, d, &mut m2);
            t.book_decision(&self.meas);
            self.twin = Some(t);
        }
        Choice { which: which[pick], cause: Cause { need: Some(need as u8), kind, strength } }
    }

    fn save(&self) -> Vec<u8> {
        let name = self.name();
        // room for it all at once (a Raw is under 330 bytes); the room changes nothing in the bytes written
        let room = 1024
            + 8 * (self.inb.len() + self.w.len())
            + self.mem.len() * 8 * (5 + NO + 15)
            + self.places.len() * 48
            + self.visited.len() * 24
            + (self.store[0].len() + self.store[1].len()) * (2 * 330 + 8 * NI + 16)
            + self.makes.len() * (40 + NMO * (24 + 8 * NT))
            + 16 * (self.takeable.len() + self.made.len() + self.tallies.len() + self.nov.len());
        let mut v = Vec::with_capacity(room);
        v.push(name.len() as u8);
        v.extend_from_slice(name.as_bytes());
        put_u(&mut v, self.inb.len() as u64);
        for x in self.inb.iter() {
            put_f(&mut v, *x);
        }
        v.push(self.learning as u8);
        for x in self.w.iter() {
            put_f(&mut v, *x);
        }
        put_u(&mut v, self.mem.len() as u64);
        for m in self.mem.iter() {
            put_u(&mut v, m.key as u64);
            put_u(&mut v, (m.key >> 64) as u64);
            put_f(&mut v, m.n);
            for x in m.mean.iter() {
                put_f(&mut v, *x);
            }
            for x in m.dev.iter().chain(m.mx.iter()).chain(m.cxx.iter()).chain(m.cxy.iter()) {
                put_f(&mut v, *x);
            }
            put_u(&mut v, m.stamp);
        }
        put_u(&mut v, self.places.len() as u64);
        for p in self.places.iter() {
            for x in [p.e, p.s, p.wat, p.en, p.n] {
                put_f(&mut v, x);
            }
            put_u(&mut v, p.stamp);
        }
        put_u(&mut v, self.visited.len() as u64);
        for &(x, y, k) in self.visited.iter() {
            put_u(&mut v, x as i64 as u64);
            put_u(&mut v, y as i64 as u64);
            put_f(&mut v, k);
        }
        for h in 0..2 {
            put_u(&mut v, self.store[h].len() as u64);
            put_u(&mut v, self.store_next[h] as u64);
            for m in self.store[h].iter() {
                m.opt.put(&mut v);
                for x in m.y.iter() {
                    put_f(&mut v, *x);
                }
                v.push(m.share_known as u8);
                v.push(m.has_next as u8);
                m.next.put(&mut v);
                put_f(&mut v, m.minutes);
            }
        }
        match self.pending {
            Some((h, k)) => {
                v.push(1);
                put_u(&mut v, h as u64);
                put_u(&mut v, k as u64);
            }
            None => v.push(0),
        }
        match self.prev.as_ref() {
            Some(p) => {
                v.push(1);
                p.put(&mut v);
            }
            None => v.push(0),
        }
        let g = &self.prev_guess;
        for x in [g.blend_res, g.slow_res, g.fast_res, g.fast_n, self.clock, self.trace_eat, self.trace_dmg, self.plain_mean, self.plain_n, self.bare_max, self.day_alive, self.day_drank, self.ctx[0], self.ctx[1]] {
            put_f(&mut v, x);
        }
        for x in self.act_min.iter().chain(self.act_n.iter()).chain(self.dcount.iter()) {
            put_f(&mut v, *x);
        }
        put_f(&mut v, self.first_drink_min);
        put_f(&mut v, self.bid);
        put_u(&mut v, self.makes.len() as u64);
        for m in self.makes.iter() {
            v.push(m.act);
            v.push(m.part);
            put_u(&mut v, m.hlook as u64);
            put_u(&mut v, m.tlook as u64);
            put_f(&mut v, m.tries);
            put_u(&mut v, m.outs.len() as u64);
            for &(lk, c, tt, tk) in m.outs.iter() {
                put_u(&mut v, lk as u64);
                put_f(&mut v, c);
                for x in tt.iter() {
                    put_f(&mut v, *x);
                }
                put_u(&mut v, tk as u64);
            }
        }
        for list in [&self.takeable, &self.made] {
            put_u(&mut v, list.len() as u64);
            for &t in list.iter() {
                put_u(&mut v, t);
            }
        }
        match self.aim {
            Some((x, y)) => {
                v.push(1);
                put_u(&mut v, x as i64 as u64);
                put_u(&mut v, y as i64 as u64);
            }
            None => v.push(0),
        }
        match self.taker {
            Some((i, l, m)) => {
                v.push(1);
                v.push(i);
                put_f(&mut v, l);
                put_f(&mut v, m);
            }
            None => v.push(0),
        }
        put_u(&mut v, self.decisions);
        v.push(self.drank as u8);
        put_u(&mut v, self.tallies.len() as u64);
        for &(k, n) in self.tallies.iter() {
            put_u(&mut v, k as u64);
            put_u(&mut v, n);
        }
        v.push(self.frozen as u8);
        // brain-a-n only: the counts the pull to try what is new reads once frozen
        if self.way == 3 {
            put_u(&mut v, self.nov.len() as u64);
            for &(k, n) in self.nov.iter() {
                put_u(&mut v, k as u64);
                put_u(&mut v, (k >> 64) as u64);
                put_f(&mut v, n);
            }
        }
        v
    }

    fn load(bytes: &[u8]) -> Self {
        let h = bytes.first().map_or(0, |&n| n as usize + 1);
        let way = if bytes.len() > h { std::str::from_utf8(&bytes[1..h]).ok().and_then(way_of) } else { None };
        assert!(way.is_some(), "saved bytes do not begin with the name {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {} or {}", NAME, NAME_PF, NAME_PVF, NAME_N, NAME_REC, NAME_REC_M, NAME_REC_P, NAME_REC_MP, NAME_REC_S, NAME_REC_K, NAME_REC_I, NAME_REC_T, NAME_REC_W, NAME_REC_P2, NAME_REC_J, NAME_REC_F, NAME_REC_C);
        let mut r = Rd { b: bytes, i: h };
        let mut a = BrainA::new();
        a.way = way.unwrap_or(0);
        let ni = r.u() as usize;
        a.inb = (0..ni).map(|_| r.f()).collect();
        a.learning = r.b() == 1;
        for x in a.w.iter_mut() {
            *x = r.f();
        }
        let nm = r.u() as usize;
        for _ in 0..nm {
            let mut m = Mem::new(r.u128(), 0);
            m.n = r.f();
            for x in m.mean.iter_mut() {
                *x = r.f();
            }
            for x in m.dev.iter_mut().chain(m.mx.iter_mut()).chain(m.cxx.iter_mut()).chain(m.cxy.iter_mut()) {
                *x = r.f();
            }
            m.stamp = r.u();
            a.mem.push(m);
        }
        let np = r.u() as usize;
        for _ in 0..np {
            let (e, s, wat, en, n) = (r.f(), r.f(), r.f(), r.f(), r.f());
            let stamp = r.u();
            a.pid_next += 1;
            a.places.push(Place { e, s, wat, en, n, stamp, seen: 0.0, pid: a.pid_next });
        }
        let nv = r.u() as usize;
        for _ in 0..nv {
            let x = r.u() as i64 as i32;
            let y = r.u() as i64 as i32;
            let k = r.f();
            a.visited.push((x, y, k));
        }
        for hh in 0..2 {
            let len = r.u() as usize;
            a.store_next[hh] = r.u() as usize;
            for _ in 0..len {
                let opt = Raw::get(&mut r);
                let mut y = [0.0; NI];
                for x in y.iter_mut() {
                    *x = r.f();
                }
                let share_known = r.b() == 1;
                let has_next = r.b() == 1;
                let next = Raw::get(&mut r);
                let minutes = r.f();
                a.store[hh].push(Moment { opt, y, share_known, has_next, next, minutes });
            }
        }
        a.pending = if r.b() == 1 {
            let hh = r.u() as usize;
            let k = r.u() as usize;
            Some((hh, k))
        } else {
            None
        };
        a.prev = if r.b() == 1 { Some(Raw::get(&mut r)) } else { None };
        a.prev_guess = Guess { blend_res: r.f(), slow_res: r.f(), fast_res: r.f(), fast_n: r.f() };
        a.clock = r.f();
        a.trace_eat = r.f();
        a.trace_dmg = r.f();
        a.plain_mean = r.f();
        a.plain_n = r.f();
        a.bare_max = r.f();
        a.day_alive = r.f();
        a.day_drank = r.f();
        a.ctx = [r.f(), r.f()];
        for x in a.act_min.iter_mut().chain(a.act_n.iter_mut()).chain(a.dcount.iter_mut()) {
            *x = r.f();
        }
        a.first_drink_min = r.f();
        a.bid = r.f();
        let nmk = r.u() as usize;
        for _ in 0..nmk {
            let act = r.b();
            let part = r.b();
            let hlook = r.u() as u32;
            let tlook = r.u() as u32;
            let tries = r.f();
            let no = r.u() as usize;
            let mut outs = vec![];
            for _ in 0..no {
                let lk = r.u() as u32;
                let c = r.f();
                let mut tt = [0.0; NT];
                for x in tt.iter_mut() {
                    *x = r.f();
                }
                let tk = r.u() as u16;
                outs.push((lk, c, tt, tk));
            }
            a.makes.push(Make { act, part, hlook, tlook, tries, outs });
        }
        let n1 = r.u() as usize;
        a.takeable = (0..n1).map(|_| r.u()).collect();
        let n2 = r.u() as usize;
        a.made = (0..n2).map(|_| r.u()).collect();
        a.aim = if r.b() == 1 {
            let x = r.u() as i64 as i32;
            let y = r.u() as i64 as i32;
            Some((x, y))
        } else {
            None
        };
        a.taker = if r.b() == 1 {
            let i = r.b();
            let l = r.f();
            let m = r.f();
            Some((i, l, m))
        } else {
            None
        };
        a.decisions = r.u();
        a.drank = r.b() == 1;
        let nt = r.u() as usize;
        for _ in 0..nt {
            let k = r.u() as u32;
            let n = r.u();
            a.tallies.push((k, n));
        }
        a.frozen = r.b() == 1;
        if a.way == 3 {
            let nn = r.u() as usize;
            for _ in 0..nn {
                let k = r.u128();
                let n = r.f();
                a.nov.push((k, n));
            }
        }
        a
    }

    fn size_bytes(&self) -> usize {
        8 * (self.w.len() + self.inb.len()) + self.mem.len() * (16 + 8 * (NO + 5)) + self.places.len() * 48 + (self.store[0].len() + self.store[1].len()) * 2 * 8 * (NT + NH + NB + NPL + 8)
    }

    fn tallies(&self) -> Vec<(u32, u64)> {
        self.tallies.clone()
    }

    fn records_made(&self) -> Option<(Option<usize>, Option<usize>, usize)> {
        if self.count_records {
            Some((self.made_at[0], self.made_at[1], self.shadow.len()))
        } else {
            None
        }
    }

    fn set_learning(&mut self, on: bool) {
        self.learning = on;
    }

    /// From now on nothing learned of what an act does or is worth changes (the slow part, the fast memory, the mean
    /// minutes of each act, what acts make takeable, the replay store); places and blocks met go on being written, except
    /// under brain-a-pf (places stop) and brain-a-pvf (places and blocks met stop). The random choice goes on.
    fn freeze_learning(&mut self) {
        self.frozen = true;
    }

    /// Each offered option of the decision just made: the value it was chosen by, its parts, the fast part's count for
    /// its key and where the guess came from. Walks to places and to blocks two out are not offered options and are not
    /// in it.
    fn explain(&self) -> Vec<OptionWhy> {
        let why_x = self.measure_terms(&self.meas);
        let mut out: Vec<OptionWhy> = self
            .why
            .iter()
            .enumerate()
            .map(|(i, &(total, why, n, source))| OptionWhy {
                option: i,
                total,
                terms: WHY_NAMES
                    .iter()
                    .zip(why.iter())
                    .filter(|(_, &v)| v != 0.0)
                    .map(|(name, &v)| (name.to_string(), v))
                    .chain(why_x.get(i).into_iter().flatten().map(|&(name, v)| (name.to_string(), v)))
                    .collect(),
                trials: n.max(0.0) as u32,
                source,
            })
            .collect();
        // MEASURING only (opening print): each offered option's extra numbers from the decision just made
        if crate::world::open_on() {
            let key = self as *const Self as usize;
            OPEN_MEAS.with(|m| {
                let m = m.borrow();
                let rows = match m.get(&key) {
                    Some(r) => r,
                    None => return,
                };
                for e in out.iter_mut() {
                    if let Some(row) = rows.get(e.option) {
                        for &(name, v) in row.iter() {
                            e.terms.push((name.to_string(), v));
                        }
                    }
                }
            });
        }
        // MEASURING only (H3, with FICKLE_GOTO=1): the walks (remembered places and walks to unmet blocks), which are not
        // offered options, as entries past the offered ones (index = the walk's place in the valued list): total, the parts
        // per minute of a walk as `why` gives them for an option, the place's promise, whether it is a walk to an unmet
        // block, whether it was picked, and v0 recomputed less v0 kept (a check that the recompute is the decision's own)
        if goto_print_on() {
            let mk = &self.meas;
            let m = self.mins(ACT_GOTO).max(guard());
            for i in mk.n_off..mk.raws.len() {
                let x = &mk.raws[i];
                let (v0, _, vt) = self.value_terms(&mk.preds[i], &mk.body, x.is_place);
                let (v0k, op, pr) = mk.split[i];
                let mut terms: Vec<(String, f64)> = vec![];
                for k in 0..9 {
                    terms.push((WHY_NAMES[k].to_string(), vt[k] / m));
                }
                terms.push(("optimism".to_string(), op / m));
                terms.push(("prom".to_string(), pr / m));
                terms.push(("front".to_string(), (x.part == PART_FRONTIER) as u8 as f64));
                terms.push(("chosen".to_string(), (mk.pick == i) as u8 as f64));
                terms.push(("dist".to_string(), x.pl[0]));
                terms.push(("v0chk".to_string(), v0 - v0k));
                out.push(OptionWhy { option: i, total: mk.vals[i], terms, trials: mk.preds[i].n.max(0.0) as u32, source: 0 });
            }
        }
        out
    }

    fn inborn(&self) -> Vec<f64> {
        self.inb.clone()
    }

    fn set_inborn(&mut self, list: &[f64]) {
        self.inb = list.to_vec();
        self.w_gen += 1;
        if (self.way == 10 || self.way == 14 || self.way == 16) && self.decisions == 0 {
            self.set_beliefs();
        }
    }

    /// TWIN CHECK only: a shadow of the same name with this list rides in this brain (before its first decision).
    fn attach_twin(&mut self, list: &[f64]) {
        let mut b = BrainA::new();
        b.way = self.way;
        b.set_inborn(list);
        self.twin = Some(Box::new(Twin { b, book: std::collections::BTreeMap::new(), out: vec![], offers: 0, nonzero: 0, key_miss: 0, born: 0, born_diff: 0, follow_miss: 0 }));
    }

    /// TWIN CHECK only: the lines the shadow's book has written since last asked.
    fn twin_lines(&mut self) -> Vec<(Option<usize>, String)> {
        match self.twin.as_mut() {
            Some(t) => std::mem::take(&mut t.out),
            None => vec![],
        }
    }
}
