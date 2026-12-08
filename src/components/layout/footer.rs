use leptos::prelude::*;
use thaw::*;

#[component]
pub fn Footer(#[prop(optional, into)] page: String) -> impl IntoView {
    view! {
        <footer>
            <Flex justify=FlexJustify::Center align=FlexAlign::Center>
                <Text>"© Copyright 2026 Dylan Manuel"</Text>
            </Flex>
        </footer>
    }
}