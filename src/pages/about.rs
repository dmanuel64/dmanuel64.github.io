use leptos::prelude::*;
use thaw::*;

#[component]
pub fn About() -> impl IntoView {
    view! {
        <Flex align=FlexAlign::Center>
            <Link>
                <Icon icon=icondata::LuMail />
            </Link>
            <Link href="https://github.com/dmanuel64">
                <Icon icon=icondata::SiGithub />
            </Link>
            <Link href="https://www.linkedin.com/in/dylan-manuel-661642169">
                <Icon icon=icondata::BsLinkedin />
            </Link>
            <Link>
                <Icon icon=icondata::SiOrcid />
            </Link>
            <Link>
                <Icon icon=icondata::SiGooglescholar />
            </Link>
        </Flex>
    }
}