extern crate alloc;
use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use leptos::ev::scroll;
use leptos::html;
use leptos::leptos_dom::helpers::window_event_listener;
use leptos::prelude::*;
use slug::slugify;
use wasm_bindgen::{closure::Closure, JsCast};
use web_sys::{
    window, Element, IntersectionObserver, IntersectionObserverEntry, IntersectionObserverInit,
};

// sync with css --navbar-height: {}px; keep it in px
const NAVBAR_HEIGHT: f64 = 72.;

#[component]
pub fn SideBarPage(ids: Vec<String>, children: Children) -> impl IntoView {
    let content_ref = NodeRef::<html::Main>::new();
    let (progress, set_progress) = signal(0.0);

    let listener = window_event_listener(scroll, move |_| {
        let Some(content) = content_ref.get() else {
            return;
        };

        let rect = content.get_bounding_client_rect();

        let Some(window) = web_sys::window() else {
            return;
        };

        let Ok(height) = window.inner_height() else {
            return;
        };

        let Some(viewport) = height.as_f64() else {
            return;
        };

        let denom = rect.height() - viewport + NAVBAR_HEIGHT;

        let progress = if denom <= 0.0 {
            if rect.top() + rect.height() <= viewport {
                1.0
            } else {
                0.0
            }
        } else {
            ((NAVBAR_HEIGHT - rect.top()) / denom).clamp(0.0, 1.0)
        };

        set_progress.set(progress);
    });

    on_cleanup(|| listener.remove());

    view! {
        <div class="page-layout">
            <main node_ref=content_ref class="page-content">
                {children()}
            </main>

            <SideBar ids=ids progress=progress />

        </div>
    }
}

#[component]
pub fn StaticPage(children: Children) -> impl IntoView {
    view! {
        <div class="page-layout">
            <main class="page-content">{children()}</main>

        </div>
    }
}

use leptos::{
    ev,
    // leptos_dom::helpers::window_event_listener,
    // prelude::*,
    // wasm_bindgen::JsCast,
    // web_sys::Element,
};

#[component]
fn SideBar(
    ids: Vec<String>,
    #[prop(default = signal(0.0).0)] progress: ReadSignal<f64>,
) -> impl IntoView {
    let active = RwSignal::new(String::new());

    // Resolve section IDs once.
    let sections: Vec<String> = ids.iter().map(|id| slugify(id.clone())).collect();

    let update_active = move || {
        let Some(window) = web_sys::window() else {
            return;
        };

        let Some(document) = window.document() else {
            return;
        };

        let activation_y = window
            .inner_height()
            .ok()
            .and_then(|height| height.as_f64())
            .unwrap_or(0.0)
            * progress.get();

        let mut selected: Option<(String, f64)> = None;
        let mut first_section: Option<String> = None;

        for slug in &sections {
            let Some(element) = document.get_element_by_id(slug) else {
                continue;
            };

            let top = element.get_bounding_client_rect().top();

            if first_section.is_none() {
                first_section = Some(slug.clone());
            }

            // Choose the last heading above the activation line.
            if top <= activation_y {
                match &selected {
                    Some((_, selected_top)) if top <= *selected_top => {}
                    _ => selected = Some((slug.clone(), top)),
                }
            }
        }

        // Before reaching the first section, select the first one.
        let next_active = selected.map(|(slug, _)| slug).or(first_section);

        if let Some(slug) = next_active {
            active.set(slug);
        }
    };

    use alloc::rc::Rc;

    let update_active = Rc::new(update_active);

    let scroll_update = Rc::clone(&update_active);
    let scroll_handle = window_event_listener(ev::scroll, move |_| scroll_update());

    let resize_update = Rc::clone(&update_active);
    let resize_handle = window_event_listener(ev::resize, move |_| resize_update());

    on_cleanup(move || {
        scroll_handle.remove();
        resize_handle.remove();
    });

    let items = ids
        .into_iter()
        .map(|id| {
            let slug = slugify(id.clone());

            view! {
                <li class="sidebar__link" class:active=move || active.get() == slug>
                    <a href=format!("#{slug}")>{id}</a>
                </li>
            }
        })
        .collect_view();

    view! {
        <aside
            class="sidebar"
            style:--progress=move || format!("{}%", progress.get() * 100.0)
        >
            <div class="sidebar__header">
                <span class="sidebar__title">
                    "On This Page"
                </span>
            </div>

            <hr />

            <div class="sidebar__section">
                {items}
            </div>

            <hr />

            <div class="sidebar__link">
                <a href="#">"Back to Top"</a>
            </div>
        </aside>
    }
}

// #[component]
// fn SideBar(
//     ids: Vec<String>,
//     #[prop(default = signal(0.0).0)] progress: ReadSignal<f64>,
// ) -> impl IntoView {
//     let active = RwSignal::new(String::new());

//     let ids_clone = ids.clone();

//     Effect::new(move |_| {
//         let callback = Closure::<dyn FnMut(js_sys::Array, IntersectionObserver)>::new({
//             let active = active;

//             move |entries: js_sys::Array, _| {
//                 for entry in entries.iter() {
//                     let entry: IntersectionObserverEntry = entry.into();

//                     if entry.is_intersecting() {
//                         let element: Element = entry.target();
//                         let id = element.id();
//                         leptos::leptos_dom::logging::console_log(&id);
//                         active.set(element.id());
//                         break;
//                     }
//                 }
//             }
//         });

//         let options = IntersectionObserverInit::new();
//         options.set_threshold(&0.0.into());

//         if let Ok(observer) =
//             IntersectionObserver::new_with_options(callback.as_ref().unchecked_ref(), &options)
//         {
//             let document = window().and_then(|w| w.document());

//             for id in &ids_clone {
//                 let slug = slugify(id);

//                 if let Some(element) = document.as_ref().and_then(|d| d.get_element_by_id(&slug)) {
//                     observer.observe(&element);
//                 }
//             }
//             core::mem::forget(observer);
//         }

//         callback.forget();
//     });

//     let items = ids
//         .iter()
//         .map(|id| {
//             let slug = slugify(id.clone());
//             view! {
//                 <li
//                     // let slug = slug;
//                     class:active=move || active.get() == slug
//                     class="sidebar__link"
//                 >
//                     <a href=format!("#{slug}")>{id.clone()}</a>
//                 </li>
//             }
//         })
//         .collect_view();

//     view! {
//         <aside
//             class="sidebar"
//             style=move || { format!("--progress: {}%;", progress.get() * 100.0) }
//         >

//             <div class="sidebar__header">
//                 <span class="sidebar__title">"On This Page"</span>

//             </div>

//             <hr />
//             <div class="sidebar__section">{items}</div>
//             <hr />

//             <div class="sidebar__link">
//                 <a href="#">"Back to Top"</a>
//             </div>
//         </aside>
//     }
// }
