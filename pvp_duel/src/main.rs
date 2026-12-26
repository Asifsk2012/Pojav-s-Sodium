use std::io::{self, Write};
use std::time::{SystemTime, UNIX_EPOCH};

const PURPLE: &str = "\x1b[35m";
const CYAN: &str = "\x1b[36m";
const RESET: &str = "\x1b[0m";
const MAX_HP: i32 = 20;

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        let seed = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(1);
        Rng(seed | 1)
    }

    fn range(&mut self, low: i32, high: i32) -> i32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        low + (self.0 % (high - low + 1) as u64) as i32
    }
}

struct Fighter {
    hp: i32,
    apples: i32,
    blocking: bool,
}

impl Fighter {
    fn new() -> Self {
        Fighter { hp: MAX_HP, apples: 2, blocking: false }
    }

    fn hearts(&self) -> String {
        let full = ((self.hp + 1) / 2) as usize;
        format!("{}{} {}/{}", "♥".repeat(full), "·".repeat(10 - full), self.hp, MAX_HP)
    }

    fn take_hit(&mut self, damage: i32) -> i32 {
        let real = if self.blocking { damage / 2 } else { damage };
        self.hp = (self.hp - real).max(0);
        real
    }

    fn eat(&mut self) {
        self.apples -= 1;
        self.hp = (self.hp + 8).min(MAX_HP);
    }
}

#[derive(Clone, Copy)]
enum Action {
    Attack,
    Crit,
    Block,
    Apple,
}

fn read_line() -> Option<String> {
    let mut line = String::new();
    match io::stdin().read_line(&mut line) {
        Ok(0) | Err(_) => None,
        Ok(_) => Some(line.trim().to_lowercase()),
    }
}

fn ask_action(player: &Fighter) -> Option<Action> {
    loop {
        print!("[1] Hit  [2] Crit  [3] Block  [4] Gapple x{}  [q] Quit > ", player.apples);
        io::stdout().flush().ok();
        match read_line()?.as_str() {
            "1" => return Some(Action::Attack),
            "2" => return Some(Action::Crit),
            "3" => return Some(Action::Block),
            "4" if player.apples > 0 => return Some(Action::Apple),
            "4" => println!("No golden apples left!"),
            "q" => return None,
            _ => println!("Type 1, 2, 3, 4 or q."),
        }
    }
}

fn bot_action(bot: &Fighter, rng: &mut Rng) -> Action {
    if bot.hp <= 8 && bot.apples > 0 && rng.range(1, 100) <= 60 {
        return Action::Apple;
    }
    match rng.range(1, 100) {
        1..=50 => Action::Attack,
        51..=75 => Action::Crit,
        _ => Action::Block,
    }
}

fn perform(name: &str, action: Action, me: &mut Fighter, enemy: &mut Fighter, rng: &mut Rng) {
    // "You hit" but "Bot hits".
    let s = if name == "You" { "" } else { "s" };
    let es = if name == "You" { "" } else { "es" };
    match action {
        Action::Attack => {
            let dealt = enemy.take_hit(rng.range(3, 5));
            println!("{name} hit{s} for {dealt}.");
        }
        Action::Crit => {
            if rng.range(1, 100) <= 55 {
                let dealt = enemy.take_hit(rng.range(6, 9));
                println!("{name} land{s} a CRIT for {dealt}!");
            } else {
                println!("{name} jump{s} for a crit and miss{es}.");
            }
        }
        Action::Block => println!("{name} raise{s} a shield."),
        Action::Apple => {
            me.eat();
            println!("{name} eat{s} a golden apple.");
        }
    }
}

/// Returns None if the player quits.
fn duel(rng: &mut Rng) -> Option<bool> {
    let mut player = Fighter::new();
    let mut bot = Fighter::new();

    loop {
        println!("\n{CYAN}YOU {}{RESET}", player.hearts());
        println!("{PURPLE}BOT {}{RESET}", bot.hearts());

        let mine = ask_action(&player)?;
        let theirs = bot_action(&bot, rng);

        // Shields go up before any hits land.
        player.blocking = matches!(mine, Action::Block);
        bot.blocking = matches!(theirs, Action::Block);

        perform("You", mine, &mut player, &mut bot, rng);
        if bot.hp == 0 {
            return Some(true);
        }
        perform("Bot", theirs, &mut bot, &mut player, rng);
        if player.hp == 0 {
            return Some(false);
        }
    }
}

fn main() {
    let mut rng = Rng::new();
    let (mut wins, mut losses) = (0, 0);
    println!("{PURPLE}=== POCKET PVP DUEL ==={RESET}");

    while let Some(won) = duel(&mut rng) {
        if won {
            wins += 1;
            println!("\n{CYAN}VICTORY!{RESET}");
        } else {
            losses += 1;
            println!("\n{PURPLE}You died.{RESET}");
        }
        print!("Score {wins}-{losses}. Play again? (y/n) > ");
        io::stdout().flush().ok();
        if read_line().as_deref() != Some("y") {
            break;
        }
    }
    println!("GG!");
}
