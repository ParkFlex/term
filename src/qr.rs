use iced::task::{Straw, sipper};
use iced::futures::StreamExt;
use reqwest_eventsource::{EventSource, Event};


use crate::config::{TermConfig, TermType};

pub fn fetch_qr(config: TermConfig) -> impl Straw<(), String, reqwest_eventsource::Error> + 'static {
    sipper(async move |mut progress| {
        let tail = config.term_type.to_string().to_lowercase();

        let public_api = match config.term_type {
            TermType::Entry => "/arrive/",
            TermType::Exit => "/leave/",
        };

        let client = reqwest::Client::builder().build().unwrap();

        let rb: reqwest::RequestBuilder = client.get(format!("{}/term/{}", config.base_url, tail));

        let mut es = EventSource::new(rb).unwrap();

        while let Some(ev) = es.next().await {
            match ev {
                Ok(Event::Open) => println!("Conn opened"),

                Ok(Event::Message(msg)) if msg.data == "hi" => (),

                Ok(Event::Message(msg)) => {
                    let endpoint = format!("{}{}{}", config.public_url, public_api, msg.data);
                    progress.send(endpoint).await
                },

                Err(err) => {
                    println!("Err: {:?}", err);
                    es.close();
                    return Err(err)
                }
            }
        }

        Ok(())
    })
}
