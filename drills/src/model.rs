//! Drill types and the practice builder. Nothing here touches the browser, so
//! `cargo test` runs it natively.

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Sport {
    Volleyball,
    Basketball,
}

impl Sport {
    pub const ALL: [Sport; 2] = [Sport::Volleyball, Sport::Basketball];

    pub fn label(self) -> &'static str {
        match self {
            Sport::Volleyball => "Volleyball",
            Sport::Basketball => "Basketball",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Sport::Volleyball => "vb",
            Sport::Basketball => "bb",
        }
    }

    pub fn from_key(key: &str) -> Option<Sport> {
        Sport::ALL.into_iter().find(|s| s.key() == key)
    }

    /// The focus chips shown for this sport, in this order.
    pub fn focuses(self) -> &'static [Focus] {
        use Focus::*;
        match self {
            Sport::Volleyball => &[
                WarmUp, Serving, Passing, Setting, Hitting, Blocking, Defense, Offense, Games, Conditioning,
            ],
            Sport::Basketball => &[
                WarmUp, BallHandling, Shooting, Finishing, Passing, Defense, Rebounding, Offense, Games,
                Conditioning,
            ],
        }
    }

    pub fn drills(self) -> &'static [Drill] {
        match self {
            Sport::Volleyball => crate::volleyball::DRILLS,
            Sport::Basketball => crate::basketball::DRILLS,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Focus {
    WarmUp,
    Serving,
    Passing,
    Setting,
    Hitting,
    Blocking,
    Defense,
    Offense,
    Games,
    Conditioning,
    BallHandling,
    Shooting,
    Finishing,
    Rebounding,
}

impl Focus {
    pub const ALL: [Focus; 14] = [
        Focus::WarmUp,
        Focus::Serving,
        Focus::Passing,
        Focus::Setting,
        Focus::Hitting,
        Focus::Blocking,
        Focus::Defense,
        Focus::Offense,
        Focus::Games,
        Focus::Conditioning,
        Focus::BallHandling,
        Focus::Shooting,
        Focus::Finishing,
        Focus::Rebounding,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Focus::WarmUp => "Warm-up",
            Focus::Serving => "Serving",
            Focus::Passing => "Passing",
            Focus::Setting => "Setting",
            Focus::Hitting => "Hitting",
            Focus::Blocking => "Blocking",
            Focus::Defense => "Defense",
            Focus::Offense => "Offense",
            Focus::Games => "Games",
            Focus::Conditioning => "Conditioning",
            Focus::BallHandling => "Ball handling",
            Focus::Shooting => "Shooting",
            Focus::Finishing => "Finishing",
            Focus::Rebounding => "Rebounding",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Focus::WarmUp => "warm",
            Focus::Serving => "serve",
            Focus::Passing => "pass",
            Focus::Setting => "set",
            Focus::Hitting => "hit",
            Focus::Blocking => "block",
            Focus::Defense => "def",
            Focus::Offense => "off",
            Focus::Games => "games",
            Focus::Conditioning => "cond",
            Focus::BallHandling => "handle",
            Focus::Shooting => "shoot",
            Focus::Finishing => "finish",
            Focus::Rebounding => "reb",
        }
    }

    pub fn from_key(key: &str) -> Option<Focus> {
        Focus::ALL.into_iter().find(|f| f.key() == key)
    }

    /// Warm-ups open a practice and games close it; the rest fill the middle.
    pub fn is_skill(self) -> bool {
        !matches!(self, Focus::WarmUp | Focus::Games)
    }
}

/// The lowest level a drill suits. A team at a level gets every drill at or below it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub enum Level {
    Beginner,
    Intermediate,
    Advanced,
}

impl Level {
    pub const ALL: [Level; 3] = [Level::Beginner, Level::Intermediate, Level::Advanced];

    pub fn label(self) -> &'static str {
        match self {
            Level::Beginner => "Beginner",
            Level::Intermediate => "Intermediate",
            Level::Advanced => "Advanced",
        }
    }

    pub fn hint(self) -> &'static str {
        match self {
            Level::Beginner => "Ages 10 to 12, or new players",
            Level::Intermediate => "Middle school and club teams",
            Level::Advanced => "High school varsity and up",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Level::Beginner => "beg",
            Level::Intermediate => "int",
            Level::Advanced => "adv",
        }
    }

    pub fn from_key(key: &str) -> Option<Level> {
        Level::ALL.into_iter().find(|l| l.key() == key)
    }
}

pub struct Video {
    /// YouTube video id, taken from a search result and checked by hand.
    pub id: &'static str,
    pub title: &'static str,
    pub channel: &'static str,
}

pub struct Drill {
    /// Unique across both sports; used for links and saved plans.
    pub id: &'static str,
    pub name: &'static str,
    pub sport: Sport,
    /// The first focus is the drill's main one.
    pub focus: &'static [Focus],
    pub level: Level,
    /// Usual length of one block of this drill.
    pub minutes: u16,
    pub players: &'static str,
    pub equipment: &'static str,
    pub summary: &'static str,
    pub steps: &'static [&'static str],
    pub cues: &'static [&'static str],
    /// Court diagram in the small language read by `crate::diagram`.
    pub diagram: &'static str,
    pub video: Option<Video>,
}

/// Drills are the same drill when their ids match.
impl PartialEq for Drill {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}

impl std::fmt::Debug for Drill {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.id)
    }
}

impl Drill {
    pub fn has(&self, focus: Focus) -> bool {
        self.focus.contains(&focus)
    }
}

#[derive(Clone, PartialEq, Debug)]
pub struct PlanInput {
    pub sport: Sport,
    pub focuses: Vec<Focus>,
    pub level: Level,
    pub minutes: u16,
    pub seed: u32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Block {
    pub drill: &'static Drill,
    /// The focus this block was picked for.
    pub focus: Focus,
    pub minutes: u16,
}

/// Small, seedable random numbers (xorshift32): enough to shuffle a drill list.
struct Rng(u32);

impl Rng {
    fn new(seed: u32) -> Rng {
        Rng(seed.wrapping_mul(2_654_435_761).max(1))
    }

    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }

    fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = (self.next() as usize) % (i + 1);
            items.swap(i, j);
        }
    }
}

/// The skill focuses a plan rotates through: the chosen ones, or every skill
/// focus of the sport when only warm-ups or games (or nothing) were chosen.
fn skill_focuses(input: &PlanInput) -> Vec<Focus> {
    let chosen: Vec<Focus> = input
        .sport
        .focuses()
        .iter()
        .copied()
        .filter(|f| f.is_skill() && input.focuses.contains(f))
        .collect();
    if chosen.is_empty() {
        input.sport.focuses().iter().copied().filter(|f| f.is_skill()).collect()
    } else {
        chosen
    }
}

/// Builds a practice of `input.minutes`: a warm-up, the chosen skills in turn,
/// and a game to finish. The same input always gives the same plan; a new seed
/// gives a different one.
pub fn build_plan(input: &PlanInput) -> Vec<Block> {
    let mut rng = Rng::new(input.seed);
    let mut pool: Vec<&'static Drill> =
        input.sport.drills().iter().filter(|d| d.level <= input.level).collect();
    rng.shuffle(&mut pool);
    let skills = skill_focuses(input);
    let total = input.minutes;

    // A drill that also trains a chosen skill makes the better opener or closer.
    let pick_role = |pool: &[&'static Drill], role: Focus| -> Option<&'static Drill> {
        pool.iter()
            .copied()
            .filter(|d| d.has(role))
            .max_by_key(|d| d.focus.iter().any(|f| skills.contains(f) && *f != role))
    };

    let warm_minutes = if total <= 90 { 10 } else { 15 };
    let game_minutes = match total {
        0..=75 => 15,
        76..=120 => 20,
        _ => 30,
    };

    let mut used: Vec<&'static Drill> = Vec::new();
    let warm = pick_role(&pool, Focus::WarmUp);
    if let Some(d) = warm {
        used.push(d);
    }
    let game = pick_role(&pool.iter().copied().filter(|d| !used.contains(d)).collect::<Vec<_>>(), Focus::Games);
    if let Some(d) = game {
        used.push(d);
    }

    let mut budget = total
        .saturating_sub(if warm.is_some() { warm_minutes } else { 0 })
        .saturating_sub(if game.is_some() { game_minutes } else { 0 });

    let mut middle: Vec<Block> = Vec::new();
    loop {
        let mut progressed = false;
        for &focus in &skills {
            if budget < 8 {
                break;
            }
            let Some(d) = pool.iter().copied().find(|d| d.has(focus) && !used.contains(d)) else {
                continue;
            };
            let minutes = d.minutes.min(budget);
            used.push(d);
            middle.push(Block { drill: d, focus, minutes });
            budget -= minutes;
            progressed = true;
        }
        if budget < 8 || !progressed {
            break;
        }
    }
    // Spread what's left over the skill blocks, 5 minutes at a time, so the
    // plan adds up to the practice length.
    let mut i = 0;
    while budget > 0 && !middle.is_empty() {
        let add = budget.min(5);
        let n = middle.len();
        middle[i % n].minutes += add;
        budget -= add;
        i += 1;
    }

    let mut plan = Vec::new();
    if let Some(d) = warm {
        plan.push(Block { drill: d, focus: Focus::WarmUp, minutes: warm_minutes });
    }
    plan.extend(middle);
    if let Some(d) = game {
        plan.push(Block { drill: d, focus: Focus::Games, minutes: game_minutes + budget });
    }
    plan
}

/// Another drill for the same slot: same focus, suits the level, not already
/// in the plan. Cycles through the options in name order.
pub fn swap_option(plan: &[Block], index: usize, level: Level) -> Option<&'static Drill> {
    let block = plan.get(index)?;
    let mut options: Vec<&'static Drill> = block
        .drill
        .sport
        .drills()
        .iter()
        .filter(|d| d.has(block.focus) && d.level <= level)
        .collect();
    options.sort_by_key(|d| d.name);
    let at = options.iter().position(|d| d.id == block.drill.id).unwrap_or(0);
    (1..options.len())
        .map(|k| options[(at + k) % options.len()])
        .find(|d| !plan.iter().any(|b| b.drill.id == d.id))
}

/// "1:05" for 65 minutes.
pub fn clock(minutes: u16) -> String {
    format!("{}:{:02}", minutes / 60, minutes % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn input(sport: Sport, focuses: &[Focus], level: Level, minutes: u16, seed: u32) -> PlanInput {
        PlanInput { sport, focuses: focuses.to_vec(), level, minutes, seed }
    }

    #[test]
    fn ids_are_unique_and_drills_are_complete() {
        let mut ids = std::collections::HashSet::new();
        for sport in Sport::ALL {
            for d in sport.drills() {
                assert!(ids.insert(d.id), "duplicate id {}", d.id);
                assert_eq!(d.sport, sport, "{} is filed under the wrong sport", d.id);
                assert!(!d.focus.is_empty(), "{} has no focus", d.id);
                for f in d.focus {
                    assert!(sport.focuses().contains(f), "{} uses focus {:?} not offered for {:?}", d.id, f, sport);
                }
                assert!(d.steps.len() >= 2, "{} needs steps", d.id);
                assert!(!d.cues.is_empty(), "{} needs coaching cues", d.id);
                assert!((5..=30).contains(&d.minutes), "{} has odd minutes", d.id);
                assert!(!d.summary.is_empty() && !d.players.is_empty() && !d.equipment.is_empty());
                if let Some(v) = &d.video {
                    assert_eq!(v.id.len(), 11, "{} video id", d.id);
                    assert!(v.id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_'));
                }
            }
        }
    }

    #[test]
    fn every_focus_has_drills_at_every_level() {
        for sport in Sport::ALL {
            for &f in sport.focuses() {
                let n = sport.drills().iter().filter(|d| d.has(f) && d.level == Level::Beginner).count();
                assert!(n >= 1, "{:?} {:?} has no beginner drill", sport, f);
                let n = sport.drills().iter().filter(|d| d.has(f)).count();
                assert!(n >= 3, "{:?} {:?} has only {} drills", sport, f, n);
            }
        }
    }

    #[test]
    fn plans_fill_the_practice_exactly() {
        for sport in Sport::ALL {
            for minutes in [60, 75, 90, 120, 150, 180] {
                for level in Level::ALL {
                    for seed in 0..20 {
                        let focuses: Vec<Focus> =
                            sport.focuses().iter().copied().skip(seed as usize % 5).take(2).collect();
                        let plan = build_plan(&input(sport, &focuses, level, minutes, seed));
                        let sum: u16 = plan.iter().map(|b| b.minutes).sum();
                        assert_eq!(sum, minutes, "{sport:?} {minutes} {level:?} {seed}");
                        assert!(plan.iter().all(|b| b.drill.level <= level));
                        assert!(plan.iter().all(|b| b.drill.has(b.focus)));
                        let mut ids: Vec<_> = plan.iter().map(|b| b.drill.id).collect();
                        ids.sort();
                        ids.dedup();
                        assert_eq!(ids.len(), plan.len(), "a drill repeats");
                        assert_eq!(plan.first().unwrap().focus, Focus::WarmUp);
                        assert_eq!(plan.last().unwrap().focus, Focus::Games);
                    }
                }
            }
        }
    }

    #[test]
    fn plans_use_the_chosen_skills() {
        let plan = build_plan(&input(Sport::Volleyball, &[Focus::Serving, Focus::Passing], Level::Advanced, 90, 7));
        let middle = &plan[1..plan.len() - 1];
        assert!(middle.iter().any(|b| b.focus == Focus::Serving));
        assert!(middle.iter().any(|b| b.focus == Focus::Passing));
        assert!(middle.iter().all(|b| matches!(b.focus, Focus::Serving | Focus::Passing)));
    }

    #[test]
    fn same_input_same_plan_new_seed_new_plan() {
        let a = build_plan(&input(Sport::Basketball, &[Focus::Shooting], Level::Advanced, 90, 1));
        let b = build_plan(&input(Sport::Basketball, &[Focus::Shooting], Level::Advanced, 90, 1));
        assert_eq!(a, b);
        let differs = (2..10).any(|s| build_plan(&input(Sport::Basketball, &[], Level::Advanced, 90, s)) != a);
        assert!(differs);
    }

    #[test]
    fn swap_gives_a_new_drill_with_the_same_focus() {
        let plan = build_plan(&input(Sport::Volleyball, &[Focus::Hitting], Level::Advanced, 60, 3));
        let i = 1;
        let new = swap_option(&plan, i, Level::Advanced).expect("hitting has more drills");
        assert!(new.has(plan[i].focus));
        assert!(plan.iter().all(|b| b.drill.id != new.id));
    }

    #[test]
    fn clock_formats() {
        assert_eq!(clock(0), "0:00");
        assert_eq!(clock(65), "1:05");
        assert_eq!(clock(180), "3:00");
    }
}
