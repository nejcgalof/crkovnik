//! Sporočila med aplikacijo in strežnikom.

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::game::{MAX_ATTEMPTS, Mark};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorBody {
    /// Stalna oznaka, na katero se lahko zanese aplikacija.
    pub code: String,
    /// Besedilo v slovenščini za prikaz igralcu.
    pub message: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct NicknameRequest {
    pub nickname: String,
}

/// Geslo, zgoščeno že na telefonu: sol in ključ, oboje šestnajstiško.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PasswordKey {
    pub salt: String,
    pub key: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub nickname: String,
    pub password: PasswordKey,
}

/// Sol igralca, s katero telefon izračuna ključ za prijavo.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Salt {
    pub salt: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub nickname: String,
    pub key: String,
}

/// Žeton strežnik izda samo enkrat, hrani pa le zgoščeno vrednost.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Credentials {
    pub player: Player,
    pub token: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Player {
    pub id: String,
    pub nickname: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Guess {
    pub word: String,
    pub marks: Vec<Mark>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GameStatus {
    /// Igralec še ni začel.
    Waiting,
    Playing,
    Solved,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Game {
    pub date: NaiveDate,
    pub length: usize,
    pub max_attempts: u8,
    pub status: GameStatus,
    pub guesses: Vec<Guess>,
    pub points: Option<u8>,
    /// Znana šele, ko igralec konča.
    pub answer: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub played: u32,
    pub solved: u32,
    /// Zaporedni dnevi z uganjeno besedo do danes.
    pub streak: u32,
    pub best_streak: u32,
    /// Koliko besed je igralec uganil v prvem, drugem … poskusu.
    pub by_attempt: [u32; MAX_ATTEMPTS as usize],
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GuessRequest {
    /// Dan, za katerega igralec misli, da ugiba. Tako poskus, oddan tik po
    /// polnoči, ne velja za novo besedo.
    pub date: NaiveDate,
    pub word: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct CreateGroupRequest {
    pub name: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct JoinGroupRequest {
    pub invite_code: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    pub invite_code: String,
    pub members: u32,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct InviteRequest {
    pub nickname: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Invite {
    pub group_id: String,
    pub group_name: String,
    pub invited_by: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Inbox {
    pub invites: Vec<Invite>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupPreview {
    pub name: String,
    pub members: u32,
    /// Igralec je že član.
    pub joined: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayEntry {
    pub player: Player,
    pub status: GameStatus,
    pub attempts: u8,
    pub points: Option<u8>,
    /// Mesto ima samo igralec, ki je končal.
    pub rank: Option<u32>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DayStandings {
    pub date: NaiveDate,
    /// Dan je mimo in rezultat se ne more več spremeniti.
    pub is_final: bool,
    pub answer: Option<String>,
    pub entries: Vec<DayEntry>,
    /// Izenačeni si zmago delijo; prazno, dokler dan ni končan.
    pub winners: Vec<Player>,
}

/// Besedilo jutranjega obvestila o zmagovalcih; brez vrstic obvestila ni.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Announcement {
    /// Dan, ki se je končal. Telefon isti dan razglasi samo enkrat.
    pub date: NaiveDate,
    pub title: String,
    pub lines: Vec<String>,
}

/// Zadnja izdana verzija aplikacije, `latest.json` na strežniku.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Latest {
    pub version: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekEntry {
    pub player: Player,
    pub rank: u32,
    pub points: u32,
    /// Točke od ponedeljka do nedelje; `None` pomeni, da igralec ni končal.
    pub days: [Option<u8>; 7],
    /// Koliko tednov je igralec doslej zmagal v tej skupini.
    pub weeks_won: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct WeekStandings {
    pub week_start: NaiveDate,
    pub is_final: bool,
    pub entries: Vec<WeekEntry>,
    pub winners: Vec<Player>,
}
