use leptos::prelude::*;
use leptos_use_color_mode::ColorMode;
use thaw::*;

#[component]
pub fn Header(#[prop(optional, into)] page: String) -> impl IntoView {
    let (mode, set_mode) =
        expect_context::<(Signal<ColorMode>, WriteSignal<ColorMode>)>();
    let is_dark = move || mode.get() == ColorMode::Dark;
    let selected_value = RwSignal::new(page);
    
    view! {
        <header>
            <LayoutHeader>
                <Flex justify=FlexJustify::SpaceBetween align=FlexAlign::Center>
                    <Text>"Dylan Manuel"</Text>
                    <Flex>
                        <TabList selected_value>
                            <Link href="/">
                                <Tab value="about">"About"</Tab>
                            </Link>
                            <Link href="/teaching">
                                <Tab value="teaching">"Teaching"</Tab>
                            </Link>
                            <Link href="/publications">
                                <Tab value="publications">"Publications"</Tab>
                            </Link>
                            <Link href="/news">
                                <Tab value="news">"News"</Tab>
                            </Link>
                            <Link href="/projects">
                                <Tab value="projects">"Projects"</Tab>
                            </Link>
                        </TabList>
                        <Button
                            appearance=ButtonAppearance::Subtle
                            icon=Signal::derive(move || {
                                if is_dark() { icondata::LuMoon } else { icondata::LuSun }
                            })
                            on_click=move |_| {
                                set_mode
                                    .set(if is_dark() { ColorMode::Light } else { ColorMode::Dark })
                            }
                        />
                        <Flex align=FlexAlign::Center>
                            <Link>
                                <Icon icon=icondata::SiMailboxdotorg />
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
                    </Flex>
                </Flex>
            </LayoutHeader>
        </header>
    }
}