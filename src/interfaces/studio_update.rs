//! The update dialog offers the stable installer and notes for the detected release.
use super::*;
use crate::integrations::studio_update::{self as update, Channel, Info};
use crate::integrations::update_run::{self as runner, Applied, Outcome};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) enum Phase {
    #[default]
    Closed,
    Checking,
    UpToDate(Info),
    Available(Info),
    /// Downloading, verifying and swapping the files in.
    Applying,
    /// Installed; waiting for the person to restart into the new version.
    Applied(String),
    Failed(String),
}

#[derive(Default)]
pub(super) struct State {
    pub phase: Phase,
    /// Where to start the new version from once it is installed.
    restart: Option<std::path::PathBuf>,
}

#[derive(Clone, Debug)]
pub(super) enum Event {
    Open,
    Checked(Result<Info, String>),
    /// "Ver la descarga": opens the page of the new release.
    Download,
    Installer,
    /// "Actualizar ahora": applies the signed release inside this app.
    Apply,
    Applied(Result<Applied, String>),
    /// "Reiniciar": opens the new version and closes this one.
    Restart,
    Opened(Result<(), String>),
    Close,
}

pub(super) fn update(state: &mut Dashboard, event: Event) -> Task<Message> {
    match event {
        Event::Open => {
            if matches!(state.update.phase, Phase::Checking) {
                return Task::none();
            }
            state.update.phase = Phase::Checking;
            return Task::perform(
                async {
                    jobs::offload(update::check)
                        .await
                        .unwrap_or_else(|| Err("No se pudo consultar las actualizaciones".into()))
                },
                |result| Message::Update(Event::Checked(result)),
            );
        }
        Event::Checked(result) => {
            state.update.phase = match result {
                Ok(info) if info.available => Phase::Available(info),
                Ok(info) => Phase::UpToDate(info),
                Err(error) => Phase::Failed(error),
            };
        }
        Event::Download | Event::Installer => {
            let installer = matches!(event, Event::Installer);
            if let Phase::Available(info) = state.update.phase.clone() {
                return Task::perform(
                    async move {
                        jobs::offload(move || update::open_download(&info, installer))
                            .await
                            .unwrap_or_else(|| Err("No se pudo abrir la descarga".into()))
                    },
                    |result| Message::Update(Event::Opened(result)),
                );
            }
        }
        Event::Apply => {
            if matches!(state.update.phase, Phase::Available(_)) {
                state.update.phase = Phase::Applying;
                return Task::perform(
                    async {
                        jobs::offload(|| match runner::run(true)? {
                            Outcome::Applied(done) => Ok(done),
                            _ => Err("No hay una versión firmada más nueva.".to_owned()),
                        })
                        .await
                        .unwrap_or_else(|| Err("No se pudo aplicar la actualización".into()))
                    },
                    |result| Message::Update(Event::Applied(result)),
                );
            }
        }
        Event::Applied(result) => {
            state.update.phase = match result {
                Ok(done) => {
                    state.update.restart = Some(done.restart);
                    Phase::Applied(done.version)
                }
                Err(error) => Phase::Failed(error),
            };
        }
        Event::Restart => {
            if let Some(exe) = state.update.restart.take() {
                match std::process::Command::new(exe).spawn() {
                    // Closing goes through the usual exit, which asks about unsaved work first.
                    Ok(_) => {
                        state.update.phase = Phase::Closed;
                        return Task::done(Message::Editor(editor::Event::Exit));
                    }
                    Err(error) => {
                        state.update.phase =
                            Phase::Failed(format!("No se pudo abrir la versión nueva: {error}"))
                    }
                }
            }
        }
        Event::Opened(result) => {
            state.update.phase = match result {
                Ok(()) => Phase::Closed,
                Err(error) => Phase::Failed(error),
            };
        }
        Event::Close => state.update.phase = Phase::Closed,
    }
    Task::none()
}

fn version(info: &Info) -> String {
    if info.current.is_empty() {
        "desconocida".to_owned()
    } else {
        info.current.clone()
    }
}

/// The dialog for the current phase, or nothing while closed.
pub(super) fn dialog(state: &Dashboard) -> Option<Element<'_, Message>> {
    let close = || {
        button(text("Cerrar").size(12))
            .padding([7, 14])
            .style(styles::secondary)
            .on_press(Message::Update(Event::Close))
    };
    let (icon, tint, title, detail, buttons): (_, _, &str, String, Element<'_, Message>) =
        match &state.update.phase {
            Phase::Closed => return None,
            Phase::Checking => (
                "refresh",
                design::accent(),
                "Buscando actualizaciones…",
                format!("Consultando el canal {}.", Channel::current().label()),
                Space::new().into(),
            ),
            Phase::UpToDate(info) => (
                "check",
                design::success(),
                "Studio está al día",
                format!("Tienes la versión {}.", version(info)),
                close().into(),
            ),
            Phase::Available(info) => {
                let applies = runner::can_apply().is_ok();
                (
                    "arrow-down",
                    design::accent(),
                    "Hay una versión nueva",
                    if applies {
                        format!(
                            "Tienes {} y está disponible {} (canal {}). Se descarga, se verifica su firma y se instala desde aquí; la versión actual queda de respaldo.",
                            version(info),
                            info.latest,
                            Channel::current().label()
                        )
                    } else {
                        format!(
                            "Tienes {} y está disponible {}. Abre el instalador descargado y sigue sus pasos para actualizar.",
                            version(info),
                            info.latest
                        )
                    },
                    row![
                        close(),
                        button(text("Notas de la versión").size(12))
                            .padding([7, 14])
                            .style(styles::secondary)
                            .on_press(Message::Update(Event::Download)),
                        if applies {
                            Some(
                                button(text("Actualizar ahora").size(12))
                                    .padding([7, 14])
                                    .style(styles::primary)
                                    .on_press(Message::Update(Event::Apply)),
                            )
                        } else {
                            update::has_installer().then(|| {
                                button(text("Descargar instalador").size(12))
                                    .padding([7, 14])
                                    .style(styles::primary)
                                    .on_press(Message::Update(Event::Installer))
                            })
                        },
                    ]
                    .spacing(10)
                    .into(),
                )
            }
            Phase::Applying => (
                "refresh",
                design::accent(),
                "Actualizando…",
                "Descargando, verificando la firma y reemplazando los archivos. No cierres Studio."
                    .into(),
                Space::new().into(),
            ),
            Phase::Applied(version) => (
                "check",
                design::success(),
                "Actualización instalada",
                format!(
                    "Ya está la versión {version}. Reinicia para usarla; guarda tu trabajo antes."
                ),
                row![
                    close(),
                    button(text("Reiniciar").size(12))
                        .padding([7, 14])
                        .style(styles::primary)
                        .on_press(Message::Update(Event::Restart)),
                ]
                .spacing(10)
                .into(),
            ),
            Phase::Failed(error) => (
                "warning",
                design::warning(),
                "No se pudo comprobar",
                format!("{error} Tu versión sigue intacta o se restauró."),
                close().into(),
            ),
        };
    let card = container(
        iced::widget::column![
            row![
                icons::icon(icon, tint, 20.0),
                text(title).size(16).font(design::UI_BOLD)
            ]
            .spacing(10)
            .align_y(iced::Center),
            text(detail).size(13).color(design::muted()),
            row![Space::new().width(Fill), buttons],
        ]
        .spacing(16),
    )
    .padding(22)
    .width(460)
    .style(styles::modal);
    Some(iced::widget::opaque(container(card).center(Fill).style(
        styles::surface(design::alpha(design::bg_deep(), 0.72)),
    )))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn newer() -> Info {
        Info {
            current: "0.6.3".into(),
            latest: "0.7.0".into(),
            available: true,
            url: "https://github.com/chxchx-dev-hp/x/releases/tag/v0.7.0".into(),
        }
    }

    #[test]
    fn the_download_is_only_requested_when_a_newer_release_was_found() {
        let mut state = super::super::editor::fixture();
        state.update.phase = Phase::UpToDate(newer());
        let _ = update(&mut state, Event::Download);
        assert!(
            matches!(state.update.phase, Phase::UpToDate(_)),
            "nothing to download"
        );
        state.update.phase = Phase::Available(newer());
        let _ = update(&mut state, Event::Download);
        assert!(
            matches!(state.update.phase, Phase::Available(_)),
            "the dialog stays until the page opened"
        );
    }

    #[test]
    fn a_page_that_could_not_open_is_reported_and_closing_always_works() {
        let mut state = super::super::editor::fixture();
        state.update.phase = Phase::Available(newer());
        let _ = update(&mut state, Event::Opened(Err("sin navegador".into())));
        assert_eq!(state.update.phase, Phase::Failed("sin navegador".into()));
        let _ = update(&mut state, Event::Close);
        assert_eq!(state.update.phase, Phase::Closed);
    }
}
