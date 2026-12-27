use crkovnik_core::{
    calendar::WEEKLY_LENGTHS,
    game::{MAX_ATTEMPTS, Mark, points},
    text::DAY_LETTERS,
};
use leptos::prelude::*;

use crate::{play::mark_class, use_app};

#[component]
pub fn Rules() -> impl IntoView {
    let app = use_app();
    let example = |letter: char, mark: Mark, meaning: &'static str| {
        view! {
            <p class="example">
                <span class=format!("tile {}", mark_class(mark))>{letter}</span>
                {meaning}
            </p>
        }
    };
    // Številke prihajajo iz pravil, zato se besedilo z njimi ne more raziti.
    let table = |head: Vec<String>, values: Vec<String>| {
        view! {
            <table>
                <tr>{head.into_iter().map(|h| view! { <th>{h}</th> }).collect_view()}</tr>
                <tr>{values.into_iter().map(|v| view! { <td>{v}</td> }).collect_view()}</tr>
            </table>
        }
    };
    view! {
        <div class="overlay">
            <section class="sheet" role="dialog" aria-labelledby="rules-title">
                <h2 id="rules-title">"Pravila igre"</h2>
                <div class="scroll">
                    <p>
                        "Vsak dan ugani eno slovensko besedo. Za vse je ista, na voljo pa imaš "
                        {MAX_ATTEMPTS} " poskusov. Po vsakem poskusu barve povedo, kako blizu si:"
                    </p>
                    {example('č', Mark::Correct, "Črka je na pravem mestu.")}
                    {example('r', Mark::Present, "Črka je v besedi, a drugje.")}
                    {example('k', Mark::Absent, "Te črke v besedi ni (več).")}

                    <h3>"Besede"</h3>
                    <ul>
                        <li>"Iskana beseda je vedno samostalnik v osnovni obliki."</li>
                        <li>
                            "Poskusiš lahko s katerokoli besedo iz slovarja, tudi z glagolom ali sklonjeno obliko."
                        </li>
                        <li>"Če besede ni v slovarju, poskus ne šteje."</li>
                        <li>"Nova beseda pride opolnoči po slovenskem času."</li>
                    </ul>

                    <h3>"Število črk po dnevih"</h3>
                    {table(
                        DAY_LETTERS.map(str::to_owned).to_vec(),
                        WEEKLY_LENGTHS.map(|n| n.to_string()).to_vec(),
                    )}

                    <h3>"Točke glede na poskus"</h3>
                    {table(
                        (1..=MAX_ATTEMPTS).map(|n| format!("{n}.")).collect(),
                        (1..=MAX_ATTEMPTS).map(|n| points(n, true).to_string()).collect(),
                    )}
                    <p class="hint">"Neuganjena ali neodigrana beseda prinese 0 točk."</p>

                    <h3>"Skupine"</h3>
                    <ul>
                        <li>"Dan osvoji, kdor zbere največ točk."</li>
                        <li>
                            "Teden traja od ponedeljka do nedelje. Osvoji ga, kdor ima največji seštevek."
                        </li>
                        <li>"Izenačeni si zmago delijo."</li>
                        <li>"Točke štejejo od dneva, ko se pridružiš skupini."</li>
                    </ul>
                </div>
                <button class="primary" on:click=move |_| app.rules.set(false)>
                    "Razumem"
                </button>
            </section>
        </div>
    }
}
