//! "Acerca de" and the read-only documentation viewer. Nothing here edits or saves a file: the
//! documents are rendered from disk each time they are opened.
use super::*;
use crate::integrations::studio_update::Channel;
use iced::widget::markdown;
use std::path::{Component, Path, PathBuf};

const REPOSITORY: &str = "https://github.com/chxchx-dev/ChxStudio";
const MAX_DOC_BYTES: u64 = 1024 * 1024;

#[derive(Default)]
pub(super) enum View {
    #[default]
    Closed,
    About,
    Doc {
        title: String,
        content: Box<markdown::Content>,
    },
    Loading(&'static str),
    Failed(String),
}

#[derive(Default)]
pub(super) struct State {
    pub view: View,
}

#[derive(Clone, Debug)]
pub(super) enum Event {
    About,
    /// Opens a project document (relative to the project folder) in the read-only viewer.
    Doc(PathBuf),
    Loaded(PathBuf, Result<String, String>),
    /// Opens the notes of this build's release ("Novedades").
    Notes,
    NotesLoaded(Result<String, String>),
    Link(String),
    Close,
}

/// Only plain relative paths inside the project: no `..`, no roots, no drive prefixes.
fn is_project_relative(path: &Path) -> bool {
    !path.as_os_str().is_empty()
        && path
            .components()
            .all(|part| matches!(part, Component::Normal(_)))
}

fn read_document(root: &Path, relative: &Path) -> Result<String, String> {
    if !is_project_relative(relative) {
        return Err("Solo se pueden abrir documentos dentro del proyecto.".to_owned());
    }
    let path = root.join(relative);
    let name = relative.display();
    let meta =
        std::fs::metadata(&path).map_err(|_| format!("No existe {name} en este proyecto."))?;
    if !meta.is_file() {
        return Err(format!("{name} no es un archivo."));
    }
    if meta.len() > MAX_DOC_BYTES {
        return Err(format!("{name} es demasiado grande para mostrarlo aquí."));
    }
    std::fs::read_to_string(&path).map_err(|error| format!("No se pudo leer {name}: {error}"))
}

pub(super) fn update(state: &mut Dashboard, event: Event) -> Task<Message> {
    match event {
        Event::About => state.about.view = View::About,
        Event::Close => state.about.view = View::Closed,
        Event::Doc(relative) => {
            let root = state.root.clone();
            return Task::perform(
                async move {
                    let target = relative.clone();
                    let result = jobs::offload(move || read_document(&root, &target))
                        .await
                        .unwrap_or_else(|| Err("No se pudo leer el documento.".into()));
                    (relative, result)
                },
                |(relative, result)| Message::About(Event::Loaded(relative, result)),
            );
        }
        Event::Notes => {
            state.about.view = View::Loading("Buscando las novedades…");
            return Task::perform(
                async {
                    jobs::offload(|| {
                        crate::integrations::release_notes::fetch(env!("CARGO_PKG_VERSION"))
                    })
                    .await
                    .unwrap_or_else(|| Err("No se pudieron consultar las novedades.".into()))
                },
                |result| Message::About(Event::NotesLoaded(result)),
            );
        }
        Event::NotesLoaded(result) => {
            state.about.view = match result {
                Ok(text) => View::Doc {
                    title: format!("Novedades de {}", env!("CARGO_PKG_VERSION")),
                    content: Box::new(markdown::Content::parse(&text)),
                },
                Err(error) => View::Failed(error),
            };
        }
        Event::Loaded(relative, result) => {
            state.about.view = match result {
                Ok(text) => View::Doc {
                    title: relative.display().to_string(),
                    content: Box::new(markdown::Content::parse(&text)),
                },
                Err(error) => View::Failed(error),
            };
        }
        Event::Link(url) => {
            if url.starts_with("https://") || url.starts_with("http://") {
                return super::chat::update(state, super::chat::Event::OpenLink(url));
            }
            // A relative link to another document stays inside the viewer.
            let target = PathBuf::from(url.split('#').next().unwrap_or_default());
            if is_project_relative(&target) {
                return update(state, Event::Doc(target));
            }
        }
    }
    Task::none()
}

/// The commit this build was made from, when it was built inside a Git checkout.
fn commit() -> &'static str {
    option_env!("CHXSTUDIO_GIT_COMMIT").unwrap_or("desconocido")
}

fn channel_note(channel: Channel) -> &'static str {
    match channel {
        Channel::Stable => "Versión estable: solo recibe versiones estables.",
        Channel::Dev => "Versión de desarrollo: recibe versiones experimentales.",
    }
}

fn link_button<'a>(label: &'a str, url: String) -> Element<'a, Message> {
    button(text(label).size(12))
        .padding([6, 12])
        .style(styles::secondary)
        .on_press(Message::About(Event::Link(url)))
        .into()
}

fn close<'a>() -> Element<'a, Message> {
    button(text("Cerrar").size(12))
        .padding([7, 14])
        .style(styles::primary)
        .on_press(Message::About(Event::Close))
        .into()
}

fn fact<'a>(label: &'a str, value: String) -> Element<'a, Message> {
    row![
        text(label).size(12).color(design::muted()).width(110),
        text(value).size(13),
    ]
    .spacing(8)
    .into()
}

fn about_card<'a>() -> iced::widget::Container<'a, Message> {
    let channel = Channel::current();
    container(
        iced::widget::column![
            row![
                brand::mark(48.0),
                iced::widget::column![
                    text("ChxStudio").size(22).font(design::UI_BOLD),
                    text(brand::tagline()).size(12).color(design::muted()),
                ]
                .spacing(2),
            ]
            .spacing(14)
            .align_y(iced::Center),
            iced::widget::column![
                fact("Versión", env!("CARGO_PKG_VERSION").to_owned()),
                fact("Canal", channel.label().to_owned()),
                fact("Commit", commit().to_owned()),
                fact("Licencia", "MIT".to_owned()),
                fact("Autor", "Christian Iglesias (ChxChx-dev)".to_owned()),
            ]
            .spacing(6),
            text(channel_note(channel)).size(12).color(design::muted()),
            text("Interfaz nativa en Rust (Iced), sin navegador embebido.")
                .size(12)
                .color(design::muted()),
            row![
                link_button("Repositorio", REPOSITORY.to_owned()),
                link_button("Lanzamientos", format!("{REPOSITORY}/releases")),
                link_button("Reportar un problema", format!("{REPOSITORY}/issues")),
            ]
            .spacing(8),
            row![Space::new().width(Fill), close()],
        ]
        .spacing(16),
    )
    .padding(24)
    .width(500)
    .style(styles::modal)
}

fn doc_card<'a>(
    title: &'a str,
    body: Element<'a, Message>,
) -> iced::widget::Container<'a, Message> {
    container(
        iced::widget::column![
            row![
                text(title).size(15).font(design::UI_BOLD),
                text("Solo lectura").size(11).color(design::muted()),
                Space::new().width(Fill),
                close(),
            ]
            .spacing(10)
            .align_y(iced::Center),
            styles::vscroll(
                container(body)
                    .padding([4, 14])
                    .max_width(820)
                    .center_x(Fill)
            )
            .height(Fill),
        ]
        .spacing(12),
    )
    .padding(20)
    .width(900)
    .height(Fill)
    .style(styles::modal)
}

pub(super) fn dialog(state: &Dashboard) -> Option<Element<'_, Message>> {
    let card = match &state.about.view {
        View::Closed => return None,
        View::About => about_card(),
        View::Doc { title, content } => doc_card(
            title,
            markdown::view(
                content.items(),
                markdown::Settings::with_text_size(14, design::theme()),
            )
            .map(|url| Message::About(Event::Link(url.to_string()))),
        ),
        View::Loading(message) => container(
            iced::widget::column![
                text(*message).size(14),
                row![Space::new().width(Fill), close()],
            ]
            .spacing(16),
        )
        .padding(22)
        .width(360)
        .style(styles::modal),
        View::Failed(error) => container(
            iced::widget::column![
                text("No se pudo abrir el documento")
                    .size(16)
                    .font(design::UI_BOLD),
                text(error.as_str()).size(13).color(design::muted()),
                row![Space::new().width(Fill), close()],
            ]
            .spacing(16),
        )
        .padding(22)
        .width(460)
        .style(styles::modal),
    };
    Some(iced::widget::opaque(
        container(card)
            .center(Fill)
            .padding(24)
            .style(styles::surface(design::alpha(design::bg_deep(), 0.72))),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_plain_relative_paths_inside_the_project_open() {
        assert!(is_project_relative(Path::new("README.md")));
        assert!(is_project_relative(Path::new(".ai/CURRENT_STATE.md")));
        assert!(!is_project_relative(Path::new("../secreto.md")));
        assert!(!is_project_relative(Path::new("/etc/passwd")));
        assert!(!is_project_relative(Path::new("")));
    }

    #[test]
    fn a_missing_oversized_or_foreign_document_is_reported_not_opened() {
        let dir = std::env::temp_dir().join(format!("chx-about-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ok.md"), "# Hola").unwrap();
        std::fs::write(dir.join("big.md"), vec![b'a'; MAX_DOC_BYTES as usize + 1]).unwrap();
        assert_eq!(read_document(&dir, Path::new("ok.md")).unwrap(), "# Hola");
        assert!(read_document(&dir, Path::new("no-existe.md")).is_err());
        assert!(
            read_document(&dir, Path::new("big.md"))
                .unwrap_err()
                .contains("grande")
        );
        assert!(read_document(&dir, Path::new("../x.md")).is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_viewer_shows_a_document_and_closes_without_touching_anything() {
        let mut state = super::super::editor::fixture();
        let _ = update(
            &mut state,
            Event::Loaded(PathBuf::from("README.md"), Ok("# Título\n\ntexto".into())),
        );
        assert!(matches!(&state.about.view, View::Doc { title, .. } if title == "README.md"));
        let _ = update(&mut state, Event::Close);
        assert!(matches!(state.about.view, View::Closed));
        let _ = update(
            &mut state,
            Event::Loaded(PathBuf::from("x.md"), Err("falla".into())),
        );
        assert!(matches!(&state.about.view, View::Failed(e) if e == "falla"));
    }
}
