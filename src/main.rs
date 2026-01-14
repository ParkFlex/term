use iced::alignment::{Horizontal, Vertical};
use iced::widget::{Container, center, qr_code};
use iced::{Element, Length, Task};
use std::time::Duration;

mod qr;
mod config;

use config::*;

pub fn main() -> iced::Result {
    let window_settings = iced::window::Settings {
            fullscreen: true,
            visible: true,
            resizable: false,
            decorations: false,
            ..iced::window::Settings::default()
        };
    iced::application(Term::init, Term::update, Term::view)
        .window(window_settings).run()
}

struct Term {
    data: String,
    qr_code: Option<qr_code::Data>,
    config: TermConfig
}

#[derive(Debug, Clone)]
enum Message {
    DataChange(String),
    Fetch,
    Refresh,
}

impl Term {
    fn init() -> (Self, Task<Message>) {
        let cfg: TermConfig = std::fs::read_to_string("./config.toml")
            .map(|s| toml::from_str(s.as_str()))
            .unwrap().unwrap();

        let it = Self {
            data: "".to_string(),
            qr_code: None,
            config: cfg
        };

        (it, Task::done(Message::Fetch))
    }

    fn update(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::DataChange(mut data) => {
                data.truncate(100);

                self.qr_code = if data.is_empty() {
                    None
                } else {
                    qr_code::Data::new(&data).ok()
                };

                self.data = data;

                Task::none()
            }

            Message::Refresh => {
               std::thread::sleep(Duration::from_secs(2));
               Task::done(Message::Fetch)
            }
    
            Message::Fetch =>
                Task::sip(qr::fetch_qr(self.config.clone()), Message::DataChange, |_| Message::Refresh)
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let qr_widget = 
            self.qr_code.as_ref().map(|data| {
                qr_code(data).total_size(self.config.size)
            });

        let content = Container::new(qr_widget)
            .align_x(Horizontal::Center)
            .align_y(Vertical::Center)
            .width(Length::Fill)
            .height(Length::Fill);

        center(content).into()
    }
}
