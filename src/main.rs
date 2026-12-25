use maud::{html, Markup, DOCTYPE};
use std::{fs, io};

const ORG: &str = "Catuscientia";

struct Projeto {
    nome: &'static str,
    subtitulo: &'static str,
    descricao: &'static str,
    planos: &'static [&'static str],
}

const PROJETOS: &[Projeto] = &[
    Projeto {
        nome: "Saileach Airgid",
        subtitulo: "Silver Willow",
        descricao: "A worldbuilding and writing system to help the writer keep tabs and maintain ideas, creations, characters, and concepts organized",
        planos: &[
            "Story statistics",
            "Search: where each character appears and where every item was last seen",
            "Mind maps",
        ],
    },
    Projeto {
        nome: "Hekaelith",
        subtitulo: "Puzzle game with exploration",
        descricao: "Nine types of greek love as places to explore and solve puzzles with mechanics born from the concept of love.",
        planos: &[],
    },
];

fn projeto(proj: &Projeto) -> Markup {
    html! {
        article {
            h3 { (proj.nome) }
            p.sub { (proj.subtitulo) ", in development" }
            p { (proj.descricao) }
            @if !proj.planos.is_empty() {
                details {
                    summary { "What is planned" }
                    ul { @for item in proj.planos { li { (item) } } }
                }
            }
        }
    }
}

fn pagina() -> Markup {
    html! {
        (DOCTYPE)
        html lang="en-UK" {
            head {
                meta charset="utf-8";
                meta name="viewport" content="width=device-width, initial-scale=1";
                meta name="description" content="Catuscientia: tools, stories, caos, and games.";
                title { "Catuscientia" }
                link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Alegreya:ital,wght@0,400;0,700;1,400&family=IM+Fell+English:ital@0;1&display=swap";
                link rel="stylesheet" href="style.css";
            }
            body {
                header {
                    h1 { "Catuscientia" }
                    p.raizes {
                        span { b { "Ca" } "os" }
                        span { "me" b { "tus" } }
                        span { "con" b { "scientia" } }
                    }
                    p.lema { "The fear of being conscious of one’s own chaos. Here, it transforms into tools, stories, and games." }
                }
                main {
                    h2 { "Projects" }
                    @for proj in PROJETOS { (projeto(proj)) }
                }
                footer {
                    a href={ "https://github.com/" (ORG) } { "Catuscientia in GitHub" }
                }
            }
        }
    }
}

fn main() -> io::Result<()> {
    fs::create_dir_all("dist")?;
    fs::write("dist/index.html", pagina().into_string())?;
    fs::copy("static/style.css", "dist/style.css")?;
    println!("Site gerado em dist/");
    Ok(())
}
