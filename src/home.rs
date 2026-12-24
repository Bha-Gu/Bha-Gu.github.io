use crate::page_template::{SideBarPage, StaticPage};
use alloc::string::ToString;
use leptos::prelude::*;

#[component]
fn Hero() -> impl IntoView {
    view! {
        <section class="hero" id="home">
            <div class="hero-content">
                <p class="hero-greeting">"Hi, I'm"</p>

                <h1 class="hero-title">"Bhaumikaditya Guleria"</h1>

                <h2 class="hero-subtitle">"Rust Software Developer"</h2>

                // <p class="hero-description">
                // "I build reliable backend services, systems software, and modern web applications using Rust.
                // I'm passionate about performance, type safety, and writing software that lasts."
                // </p>

                <div class="cta-buttons">
                    <a href="#projects" class="btn btn-primary">
                        <i class="fas fa-code"></i>
                        "Projects"
                    </a>

                    <a href="#contact" class="btn btn-secondary">
                        <i class="fas fa-envelope"></i>
                        "Contact"
                    </a>
                </div>
            </div>
        </section>
    }
}

#[component]
fn About() -> impl IntoView {
    view! {
        <section class="about" id="about">

            <h2>"About Me"</h2>

            // <h6>"Work in Progress"</h6>
            <p>
                "I'm a software developer with a strong interest in systems programming,
                backend engineering, and modern web development using Rust."
            </p>

            <p>
                "I enjoy solving challenging problems, learning how software works under
                the hood, and building applications that are fast, reliable, and easy
                to maintain."
            </p>
        </section>
    }
}

#[component]
pub fn Skills() -> impl IntoView {
    let skills: [(&str, &[&str]); _] = [
        ("Languages", &["Rust", "Python", "HTML", "CSS"]),
        ("Frontend", &["Leptos"]),
        (
            "Libraries & Frameworks",
            &["Polars", "PyO3", "Pandas", "Numpy"],
        ),
        (
            "Machine Learning",
            &["Data Analysis", "Logical Analysis of Data (LAD)"],
        ),
        (
            "Cybersecurity",
            &["Intrusion Detection Systems (IDS)", "Network Security"],
        ),
        ("Tools", &["Git", "Docker", "Linux"]),
    ];
    let skills = skills
        .into_iter()
        .map(|x| {
            view! {
                <div class="skill-category">
                    <h3>{x.0}</h3>
                    <div>{x.1.iter().map(|&x| view! { <span>{x}</span> }).collect_view()}</div>
                </div>
            }
        })
        .flat_map(|x| [view! { <hr /> }.into_any(), x.into_any()])
        .skip(1)
        .collect_view();

    view! {
        <section class="skills" id="skills">

            <h2>"Skills"</h2>

            <div class="skill-grid">

                {skills}

            </div>

        </section>
    }
}

#[component]
pub fn Projects() -> impl IntoView {
    view! {
        <section class="projects" id="projects">

            <h2>"Featured Projects"</h2>

            <article class="project-card">
                <h3>"LAD-rs"</h3>
                <p>
                    "A Rust implementation of a modified Logical Analysis of Data (LAD) algorithm for multiclass classification, featuring custom numerical binarization, binary encoding of nominal features, and discriminative pattern-based rule generation."
                </p>
                <div class="project-tech-stack">
                    <span>"LAD"</span>
                    <span>"Machine Learning"</span>
                    <span>"Classification"</span>
                    <span>"Binarization"</span>
                    <span>"Rule Generation"</span>
                    <span>"Rust"</span>
                    <span>"Polars"</span>
                </div>
                <br />
                <div class="project-links">
                    <a
                        href="https://github.com/Bha-Gu/lad_rs"
                        target="_blank"
                        rel="noopener noreferrer"
                        class="project-grid"
                    >

                        <svg
                            xmlns="http://www.w3.org/2000/svg"
                            width="100"
                            height="30"
                            fill="currentColor"
                            class="bi bi-github"
                            viewBox="0 0 60 20"
                        >
                            <path
                                d="M8 0C3.58 0 0 3.58 0 8c0 3.54 2.29 6.53 5.47 7.59.4.07.55-.17.55-.38 0-.19-.01-.82-.01-1.49-2.01.37-2.53-.49-2.69-.94-.09-.23-.48-.94-.82-1.13-.28-.15-.68-.52-.01-.53.63-.01 1.08.58 1.23.82.72 1.21 1.87.87 2.33.66.07-.52.28-.87.51-1.07-1.78-.2-3.64-.89-3.64-3.95 0-.87.31-1.59.82-2.15-.08-.2-.36-1.02.08-2.12 0 0 .67-.21 2.2.82.64-.18 1.32-.27 2-.27s1.36.09 2 .27c1.53-1.04 2.2-.82 2.2-.82.44 1.1.16 1.92.08 2.12.51.56.82 1.27.82 2.15 0 3.07-1.87 3.75-3.65 3.95.29.25.54.73.54 1.48 0 1.07-.01 1.93-.01 2.2 0 .21.15.46.55.38A8.01 8.01 0 0 0 16 8c0-4.42-3.58-8-8-8"

                                transform="translate(0 4) scale(0.75)"
                            />

                            <text x="20" y="16" font-size="12" font-family="sans-serif">
                                GitHub
                            </text>
                        </svg>
                    </a>
                </div>

            </article>
        // </div>
        </section>
    }
}
#[component]
pub fn Papers() -> impl IntoView {
    view! {
        <section class="papers" id="papers">

            <h2>"Published Papers"</h2>

            <div class="paper-grid">

                <article class="paper-card">

                    <h3>"IDS-LAD: Intrusion detection system using logical analysis of data"</h3>

                    <p>
                        "Intrusion Detection Systems are essential for networks to ensure the confidentiality, integrity, and availability of data. In today’s increasingly interconnected world, IDS remain a critical component of cybersecurity strategies. Traditional IDS, and even recent Deep Learning based approaches, often suffer from high false positive rates, computational inefficiencies, and limited adaptability. To address these challenges, We proposed a LAD-based IDS model in which we introduced a binarization technique that efficiently extracts critical patterns from heterogeneous and imbalanced network traffic data. The proposed model is evaluated using well-known datasets, such as NSL-KDD and KDD-Cup99, to ensure a rigorous assessment against diverse attack scenarios. Experimental evaluation reveals that the IDS-LAD-based method achieved an accuracy of 80.026% and 99.872%, precision of 80.921% and 99.870%, recall of 81.260% and 99.782%, and an F2-Score of 80.498% and 99.865% on the NSL-KDD and KDD-Cup99 datasets, respectively."
                    </p>

                    <div class="paper-tags">
                        <span>"IDS"</span>
                        <span>"LAD"</span>
                        <span>"Binarization"</span>
                        <span>"Anomaly Detection"</span>
                        <span>"Network traffic analysis"</span>
                    </div>
                    <br />
                    <div class="paper-links">
                        <a
                            href="https://link.springer.com/article/10.1007/s10586-025-05724-z"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            // <img src="path/to/image.svg" alt="Description of the image" width="100" height="100"/>
                            <img class="light" src="assets/vectors/springer.svg" alt="Springer" />
                            <img
                                class="dark"
                                src="assets/vectors/springer-dark.svg"
                                alt="Springer"
                            />
                        </a>
                    </div>

                </article>

                <article class="paper-card">

                    <h3>"LAD-Based Intrusion Detection System with Recursive Rule Generation"</h3>

                    <p>

                        "Intrusion Detection Systems (IDS) ensure the confidentiality, integrity, and availability of the data within a network. In today’s increasingly interconnected world, IDS is a major component of cybersecurity strategies. Traditional IDS, and even recent deep learning based approaches, often have high false positive rates, computational inefficiencies, and limited adaptability. To combat these challenges, we proposed a LAD-based IDS model in which we proposed a binarization technique that efficiently extracts critical patterns from heterogeneous and imbalanced network traffic data, and a modification to LAD’s rule generation that recursively generate rules one at a time. The proposed model is evaluated using well-known datasets, such as NSL-KDD and KDD-Cup99 (10%), to ensure a rigorous assessment against various attack scenarios. Experimental evaluation reveals that the IDS-LAD-based method achieved an accuracy of 82.474% and 99.942%, precision of 84.831% and 99.941%, recall of 82.474% and 99.942%, and an F2-Score of 82.519% and 99.941% on the NSL-KDD and KDD-Cup99 (10%) datasets, respectively. We have gained an accuracy of 2.47% and 0.30% in NSL-KDD and KDD-Cup99 (10%) datasets, respectively."

                    </p>

                    <div class="paper-tags">
                        <span>"Anomaly Detection"</span>
                        <span>"Binarization"</span>
                        <span>"IDS"</span>
                        <span>"LAD"</span>
                        <span>"Network traffic analysis"</span>
                    </div>
                    <br />
                    <div class="paper-links">
                        <a
                            href="https://easychair.org/publications/paper/nLc8"
                            target="_blank"
                            rel="noopener noreferrer"
                        >
                            <span>EasyChair</span>
                        </a>
                    </div>

                </article>

            </div>

        </section>
    }
}
#[component]
pub fn Education() -> impl IntoView {
    view! {
        <section class="education" id="education">

            <h2>"Education"</h2>

            <article class="education-card">

                <h3>"Master of Technology (M.Tech) – Computer Science & Engineering"</h3>

                <p class="institution">
                    "National Institute of Technology Uttarakhand (NIT Uttarakhand)"
                </p>

                <p class="duration">"2023 – 2025"</p>

                <p>"CGPA: 8.23"</p>

                <p>"Specialization: Artificial Intelligence & Machine Learning (AI & ML)"</p>

                <p>
                    "Major Project: Intrusion Detection System using Logical Analysis of Data (LAD)."
                </p>

            </article>

            <article class="education-card">

                <h3>
                    "Bachelor of Technology (B.Tech) – Electronics & Communication Engineering"
                </h3>

                <p class="institution">
                    "Jawaharlal Nehru Government Engineering College (JNGEC), Sundernagar
                    | Himachal Pradesh Technical University (HPTU)"
                </p>

                <p class="duration">"2019 – 2023"</p>

                <p>"CGPA: 6.67"</p>

            </article>

        </section>
    }
}

#[component]
pub fn Contact() -> impl IntoView {
    view! {
        <section class="contact" id="contact">

            <h2>"Let's Connect"</h2>

            <p>
                "Whether you have an interesting project, an internship opportunity,
                or simply want to talk about Rust, I'd be happy to hear from you."
            </p>

            <div class="contact-links">

                <a href="mailto:bhaumik050402@gmail.com">"Email"</a>

                <a href="https://github.com/Bha-Gu">"GitHub"</a>

                <a href="https://linkedin.com/in/bhaumikaditya-guleria-555aa937a">"LinkedIn"</a>

            </div>

        </section>
    }
}

#[component]
pub fn Home() -> impl IntoView {
    let ids = [
        "About".to_string(),
        "Skills".to_string(),
        "Projects".to_string(),
        "Papers".to_string(),
        "Education".to_string(),
    ];
    view! {
        <StaticPage>
            <Hero />
        </StaticPage>
        <SideBarPage ids=ids.to_vec()>
            <div class="portfolio">
                <About />
                <Skills />
                <Projects />
                <Papers />
                <Education />
            </div>
        </SideBarPage>
        <StaticPage>
            <Contact />
        </StaticPage>
    }
}
