use leptos::prelude::*;
use leptos_meta::*;
use leptos_router::{components::*, path};
use leptos_use_color_mode::{use_color_mode, ColorMode, UseColorModeReturn};
use thaw::*;

// Modules
mod components;
mod pages;
mod content;

// Top-Level pages
use crate::{components::layout, pages::About};

/// An app router which renders the homepage and handles 404's
#[component]
pub fn App() -> impl IntoView {
    // Provides context that manages stylesheets, titles, meta tags, etc.
    provide_meta_context();

    let UseColorModeReturn { mode, set_mode, .. } = use_color_mode();
    let theme = RwSignal::new(Theme::light());
    Effect::new(move |_| {
        theme.set(match mode.get() {
            ColorMode::Dark => Theme::dark(),
            _ => Theme::light(),
        });
    });
    provide_context((mode, set_mode));

    view! {
        <Html attr:lang="en" attr:dir="ltr" attr:data-theme="light" />

        // Sets the document title
        <Title text="Dylan Manuel" />

        // Injects metadata in the <head> of the page
        <Meta charset="UTF-8" />
        <Meta name="viewport" content="width=device-width, initial-scale=1.0" />

        <ConfigProvider theme>
            <Router>
                <Layout content_class="site">
                    <layout::Header page="about" />
                    <main class="site-main">
                        <Routes fallback=|| view! { NotFound }>
                            <Route path=path!("/") view=About />
                            <Route path=path!("/about") view=About />
                            <Route path=path!("/home") view=About />
                        </Routes>
                    </main>
                    <layout::Footer />
                </Layout>
            </Router>
        </ConfigProvider>
    }
}
