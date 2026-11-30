mod basketball;
mod diagram;
mod model;
mod volleyball;

use leptos::prelude::*;
use model::{build_plan, clock, swap_option, Block, Drill, Focus, Level, PlanInput, Sport};

const STORE_KEY: &str = "practice-planner:v1";
const LENGTHS: [u16; 5] = [60, 90, 120, 150, 180];

/// What the coach picked last time, kept in this browser.
#[derive(Clone, PartialEq)]
struct Prefs {
    sport: Sport,
    focuses: Vec<Focus>,
    level: Level,
    minutes: u16,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs { sport: Sport::Volleyball, focuses: Vec::new(), level: Level::Intermediate, minutes: 90 }
    }
}

impl Prefs {
    fn encode(&self) -> String {
        let focuses: Vec<&str> = self.focuses.iter().map(|f| f.key()).collect();
        format!(
            "sport={};focus={};level={};min={}",
            self.sport.key(),
            focuses.join(","),
            self.level.key(),
            self.minutes
        )
    }

    fn decode(s: &str) -> Prefs {
        let mut p = Prefs::default();
        for part in s.split(';') {
            match part.split_once('=') {
                Some(("sport", v)) => p.sport = Sport::from_key(v).unwrap_or(p.sport),
                Some(("focus", v)) => p.focuses = v.split(',').filter_map(Focus::from_key).collect(),
                Some(("level", v)) => p.level = Level::from_key(v).unwrap_or(p.level),
                Some(("min", v)) => {
                    p.minutes = v.parse().ok().filter(|m| LENGTHS.contains(m)).unwrap_or(p.minutes)
                }
                _ => {}
            }
        }
        p
    }

    fn load() -> Prefs {
        // Storage can be missing or blocked (private windows): then start fresh.
        window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|s| s.get_item(STORE_KEY).ok().flatten())
            .map(|s| Prefs::decode(&s))
            .unwrap_or_default()
    }

    fn save(&self) {
        if let Some(s) = window().local_storage().ok().flatten() {
            let _ = s.set_item(STORE_KEY, &self.encode());
        }
    }
}

fn reduced_motion() -> bool {
    window()
        .match_media("(prefers-reduced-motion: reduce)")
        .ok()
        .flatten()
        .is_some_and(|m| m.matches())
}

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Plan,
    Library,
}

#[component]
fn App() -> impl IntoView {
    let start = Prefs::load();
    let sport = RwSignal::new(start.sport);
    let focuses = RwSignal::new(start.focuses);
    let level = RwSignal::new(start.level);
    let minutes = RwSignal::new(start.minutes);
    let seed = RwSignal::new((js_sys_now() as u32) % 10_000);
    let tab = RwSignal::new(Tab::Plan);
    let plan = RwSignal::new(Vec::<Block>::new());

    let online = RwSignal::new(window().navigator().on_line());
    let _ = window_event_listener(leptos::ev::online, move |_| online.set(true));
    let _ = window_event_listener(leptos::ev::offline, move |_| online.set(false));
    provide_context(Online(online));
    provide_context(Animate(!reduced_motion()));

    Effect::new(move |_| {
        let input = PlanInput {
            sport: sport.get(),
            focuses: focuses.get(),
            level: level.get(),
            minutes: minutes.get(),
            seed: seed.get(),
        };
        Prefs { sport: input.sport, focuses: input.focuses.clone(), level: input.level, minutes: input.minutes }
            .save();
        plan.set(build_plan(&input));
    });

    let toggle_focus = move |f: Focus| {
        focuses.update(|v| {
            if let Some(i) = v.iter().position(|x| *x == f) {
                v.remove(i);
            } else {
                v.push(f);
            }
        })
    };

    let swap = Callback::new(move |i: usize| {
        let lvl = level.get_untracked();
        plan.update(|p| {
            if let Some(d) = swap_option(p, i, lvl) {
                p[i].drill = d;
            }
        });
    });

    view! {
        <header class="top">
            <div class="bar">
                <a class="home" href="../" aria-label="Back to rpforonda.github.io">"←"</a>
                <h1>"Practice Planner"</h1>
            </div>
            <nav class="sports" aria-label="Sport">
                {Sport::ALL
                    .into_iter()
                    .map(|s| {
                        view! {
                            <button
                                class="sport"
                                class:on=move || sport.get() == s
                                aria-pressed=move || (sport.get() == s).to_string()
                                on:click=move |_| sport.set(s)
                            >
                                {s.label()}
                            </button>
                        }
                    })
                    .collect_view()}
            </nav>
        </header>
        <main>
            <section class="pick" aria-labelledby="pick-h">
                <h2 id="pick-h">"What do you want to work on?"</h2>
                <div class="chips">
                    {move || {
                        sport
                            .get()
                            .focuses()
                            .iter()
                            .copied()
                            .map(|f| {
                                view! {
                                    <button
                                        class="chip"
                                        class:on=move || focuses.get().contains(&f)
                                        aria-pressed=move || focuses.get().contains(&f).to_string()
                                        on:click=move |_| toggle_focus(f)
                                    >
                                        {f.label()}
                                    </button>
                                }
                            })
                            .collect_view()
                    }}
                </div>
                <p class="hint">
                    {move || {
                        if focuses.get().iter().any(|f| f.is_skill()) {
                            "Your plan rotates through the skills you picked."
                        } else {
                            "Pick one or more, or leave them all off for a mix of everything."
                        }
                    }}
                </p>
                <div class="row">
                    <h3>"Practice length"</h3>
                    <div class="seg">
                        {LENGTHS
                            .into_iter()
                            .map(|m| {
                                view! {
                                    <button
                                        class:on=move || minutes.get() == m
                                        aria-pressed=move || (minutes.get() == m).to_string()
                                        on:click=move |_| minutes.set(m)
                                    >
                                        {if m % 60 == 0 { format!("{} h", m / 60) } else { format!("{} h", m as f32 / 60.0) }}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                </div>
                <div class="row">
                    <h3>"Team level"</h3>
                    <div class="seg">
                        {Level::ALL
                            .into_iter()
                            .map(|l| {
                                view! {
                                    <button
                                        class:on=move || level.get() == l
                                        aria-pressed=move || (level.get() == l).to_string()
                                        on:click=move |_| level.set(l)
                                    >
                                        {l.label()}
                                    </button>
                                }
                            })
                            .collect_view()}
                    </div>
                    <p class="hint">{move || level.get().hint()}</p>
                </div>
            </section>

            <nav class="tabs" aria-label="View">
                <button class:on=move || tab.get() == Tab::Plan on:click=move |_| tab.set(Tab::Plan)>
                    "Practice plan"
                </button>
                <button class:on=move || tab.get() == Tab::Library on:click=move |_| tab.set(Tab::Library)>
                    "All drills"
                </button>
            </nav>

            <Show when=move || tab.get() == Tab::Plan fallback=move || view! { <Library sport focuses level/> }>
                <section class="plan" aria-label="Practice plan">
                    <div class="plan-head">
                        <p>
                            {move || {
                                let p = plan.get();
                                format!("{} drills · {}", p.len(), clock(p.iter().map(|b| b.minutes).sum()))
                            }}
                        </p>
                        <button class="ghost" on:click=move |_| seed.update(|s| *s = s.wrapping_add(1))>
                            "↻ New plan"
                        </button>
                    </div>
                    <ol class="blocks">
                        {move || {
                            let p = plan.get();
                            let mut at = 0;
                            p.iter()
                                .enumerate()
                                .map(|(i, b)| {
                                    let start = at;
                                    at += b.minutes;
                                    view! {
                                        <li>
                                            <DrillCard
                                                drill=b.drill
                                                at=Slot { start, minutes: b.minutes, focus: b.focus }
                                                on_swap=Callback::new(move |_| swap.run(i))
                                            />
                                        </li>
                                    }
                                })
                                .collect_view()
                        }}
                    </ol>
                </section>
            </Show>
        </main>
        <footer class="foot">
            <p>
                "Diagrams and steps work offline. Videos need a connection and play from YouTube. Made by "
                <a href="../">"Roel Foronda"</a> "."
            </p>
        </footer>
    }
}

#[derive(Clone, Copy)]
struct Online(RwSignal<bool>);
#[derive(Clone, Copy)]
struct Animate(bool);

/// Milliseconds since 1970: seeds the first plan so each visit starts fresh.
fn js_sys_now() -> f64 {
    leptos::web_sys::js_sys::Date::now()
}

#[component]
fn Library(sport: RwSignal<Sport>, focuses: RwSignal<Vec<Focus>>, level: RwSignal<Level>) -> impl IntoView {
    let list = move || {
        let chosen = focuses.get();
        let lvl = level.get();
        let mut drills: Vec<&'static Drill> = sport
            .get()
            .drills()
            .iter()
            .filter(|d| d.level <= lvl)
            .filter(|d| chosen.is_empty() || d.focus.iter().any(|f| chosen.contains(f)))
            .collect();
        drills.sort_by_key(|d| (sport.get().focuses().iter().position(|f| *f == d.focus[0]), d.level, d.name));
        drills
    };
    view! {
        <section class="library" aria-label="All drills">
            <p class="plan-head">
                {move || {
                    let n = list().len();
                    format!("{n} drill{} for your picks and level", if n == 1 { "" } else { "s" })
                }}
            </p>
            <ul class="blocks">
                {move || {
                    list()
                        .into_iter()
                        .map(|d| view! { <li><DrillCard drill=d/></li> })
                        .collect_view()
                }}
            </ul>
        </section>
    }
}

#[derive(Clone, Copy)]
struct Slot {
    start: u16,
    minutes: u16,
    focus: Focus,
}

#[component]
fn DrillCard(
    drill: &'static Drill,
    #[prop(optional)] at: Option<Slot>,
    #[prop(optional)] on_swap: Option<Callback<()>>,
) -> impl IntoView {
    let open = RwSignal::new(false);
    let Animate(animate_default) = use_context().unwrap_or(Animate(true));
    let animate = RwSignal::new(animate_default);
    let tags: Vec<&'static str> = drill.focus.iter().map(|f| f.label()).collect();
    let meta = match at {
        Some(s) => format!("{} – {} · {}", clock(s.start), clock(s.start + s.minutes), s.focus.label()),
        None => format!("{} min · {}", drill.minutes, tags.join(", ")),
    };
    let body_id = format!("d-{}-{}", drill.id, at.map(|s| s.start).unwrap_or(0));
    let parsed = diagram::parse(drill.diagram).ok();
    view! {
        <article class="card" class:open=move || open.get()>
            <button
                class="card-head"
                aria-expanded=move || open.get().to_string()
                aria-controls=body_id.clone()
                on:click=move |_| open.update(|o| *o = !*o)
            >
                <span class="meta">{meta}</span>
                <span class="name">{drill.name}</span>
                <span class="sum">{drill.summary}</span>
                {at.map(|s| view! { <span class="mins">{s.minutes} " min"</span> })}
            </button>
            <Show when=move || open.get()>
                <div class="card-body" id=body_id.clone()>
                    <dl class="facts">
                        <div><dt>"Players"</dt><dd>{drill.players}</dd></div>
                        <div><dt>"Equipment"</dt><dd>{drill.equipment}</dd></div>
                        <div><dt>"Level"</dt><dd>{drill.level.label()} " and up"</dd></div>
                    </dl>
                    {parsed.clone().map(|d| {
                        let d2 = d.clone();
                        view! {
                            <figure class="diagram">
                                <div inner_html=move || diagram::svg(&d2, animate.get(), drill.name)></div>
                                <figcaption>
                                    <span class="legend">
                                        <i class="k a"></i> "Team" <i class="k b"></i> "Partners or opponents"
                                        <i class="k coach"></i> "Coach" <i class="k ball"></i> "Ball"
                                    </span>
                                    <button class="ghost small" on:click=move |_| animate.update(|a| *a = !*a)>
                                        {move || if animate.get() { "❚❚ Pause" } else { "▶ Play" }}
                                    </button>
                                </figcaption>
                            </figure>
                        }
                    })}
                    <h4>"How to run it"</h4>
                    <ol class="steps">{drill.steps.iter().map(|s| view! { <li>{*s}</li> }).collect_view()}</ol>
                    <h4>"Coaching cues"</h4>
                    <ul class="cues">{drill.cues.iter().map(|s| view! { <li>{*s}</li> }).collect_view()}</ul>
                    <Video drill/>
                    {on_swap.map(|cb| {
                        view! {
                            <button class="ghost swap" on:click=move |_| cb.run(())>
                                "⇄ Swap for another " {at.map(|s| s.focus.label().to_lowercase())} " drill"
                            </button>
                        }
                    })}
                </div>
            </Show>
        </article>
    }
}

#[component]
fn Video(drill: &'static Drill) -> impl IntoView {
    let Online(online) = use_context().unwrap_or(Online(RwSignal::new(true)));
    let load = RwSignal::new(false);
    match &drill.video {
        None => view! { <p class="novideo">"No demo video for this drill yet. The diagram above shows it."</p> }
            .into_any(),
        Some(v) => {
            let watch = format!("https://www.youtube.com/watch?v={}", v.id);
            let id = v.id;
            view! {
                <div class="video">
                    <h4>"Demo video"</h4>
                    <Show
                        when=move || online.get()
                        fallback=|| view! { <p class="novideo">"You're offline. The video plays once you're back online; the diagram and steps above work without it."</p> }
                    >
                        <Show
                            when=move || load.get()
                            fallback=move || view! {
                                <button class="play" on:click=move |_| load.set(true)>
                                    <span class="tri">"▶"</span>
                                    <span>
                                        <b>{v.title}</b>
                                        <small>{v.channel}</small>
                                    </span>
                                </button>
                            }
                        >
                            <div class="frame">
                                <iframe
                                    src=format!("https://www.youtube-nocookie.com/embed/{id}?rel=0&playsinline=1&autoplay=1")
                                    title=v.title
                                    allow="accelerometer; autoplay; encrypted-media; gyroscope; picture-in-picture; fullscreen"
                                    referrerpolicy="strict-origin-when-cross-origin"
                                    allowfullscreen
                                ></iframe>
                            </div>
                        </Show>
                    </Show>
                    <a class="yt" href=watch target="_blank" rel="noopener">"Watch on YouTube ↗"</a>
                </div>
            }
            .into_any()
        }
    }
}

fn main() {
    std::panic::set_hook(Box::new(|info| leptos::web_sys::console::error_1(&info.to_string().into())));
    mount_to_body(App);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefs_round_trip_and_ignore_junk() {
        let p = Prefs {
            sport: Sport::Basketball,
            focuses: vec![Focus::Shooting, Focus::Defense],
            level: Level::Advanced,
            minutes: 150,
        };
        assert!(Prefs::decode(&p.encode()) == p);
        let junk = Prefs::decode("sport=xx;focus=nope,serve;level=?;min=7");
        assert!(junk.sport == Sport::Volleyball);
        assert_eq!(junk.focuses, vec![Focus::Serving]);
        assert_eq!(junk.minutes, 90);
    }
}
