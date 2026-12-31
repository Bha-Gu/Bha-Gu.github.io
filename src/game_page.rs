extern crate alloc;
use alloc::format;

use crate::page_template::StaticPage;

use leptos::prelude::*;
use leptos_router::components::{Outlet, A};

#[component]
pub fn GamePage(
    game_id: &'static str,
    #[prop(default = "800px")] width: &'static str,
    #[prop(default = "600px")] height: &'static str,
) -> impl IntoView {
    let address = format!("https://bha-gu.github.io/{game_id}/");

    view! {
        <div style="position: relative;">
            <iframe
                style=format!(
                    "
                display: block;
                width: {width};
                height: {height};
                // flex: 1;
                // min-height: 0;
                
                border: 1px solid #444;
                border-radius: 12px;
                box-shadow: 0 4px 12px rgba(0, 0, 0, 0.25);
                border: none;
                position: relative;
                left: 50%;
                transform: translateX(-50%);                    
                ",
                )
                class="game-frame"
                src=address
            />
        // width=width
        // height=height
        </div>
    }
}

#[component]
pub fn GameList(game_list: &'static [(&'static str, &'static str)]) -> impl IntoView {
    let games = game_list
        .iter()
        .map(|&(href, name)| view! { <A href=href>{name}</A> })
        .collect_view();

    view! {
        <StaticPage>
            <div class="game-list">
                <h2>"Games"</h2>

                <div class="games-list">
                    // <A href="Pong">"Pong"</A>
                    // <A href="GameOfLife">"Game of Life"</A>
                    {games} // <A href="Hashing">"Hashing"</A>
                    <A href="" exact=true>
                        "Unload"
                    </A>
                </div>
                <Outlet />
            </div>
        </StaticPage>
    }
}
