use std::{
    sync::mpsc,
    thread,
    time::{Duration, Instant},
};

use color_eyre::eyre::Result;
use crossterm::event::{self, KeyEvent, KeyEventKind};

/// Terminal events
#[derive(Debug, Clone, Copy)]
pub enum Event {
    Tick,
    Key(KeyEvent),
}

pub struct EventHandler {
    #[allow(dead_code)]
    sender: mpsc::Sender<Event>,
    receiver: mpsc::Receiver<Event>,
    #[allow(dead_code)]
    handler: thread::JoinHandle<()>,
}

impl EventHandler {
    pub fn new(tick_rate: u64) -> Self {
        let tick_rate = Duration::from_millis(tick_rate);
        let (sender, receiver) = mpsc::channel();
        let handler = {
            let sender = sender.clone();
            thread::spawn(move || {
                let mut last_tick = Instant::now();
                loop {
                    let timeout = tick_rate
                        .checked_sub(last_tick.elapsed())
                        .unwrap_or(tick_rate);

                    if event::poll(timeout).expect("unable to poll for event") {
                        match event::read().expect("unable to read event") {
                            event::Event::FocusGained => unimplemented!(),
                            event::Event::FocusLost => unimplemented!(),
                            event::Event::Key(key_event) => {
                                if key_event.kind == KeyEventKind::Press {
                                    sender
                                        .send(Event::Key(key_event))
                                        .expect("failed to send terminal event");
                                }
                            }
                            event::Event::Mouse(_) => unimplemented!(),
                            event::Event::Paste(_) => unimplemented!(),
                            event::Event::Resize(_, _) => unimplemented!(),
                        }
                    }

                    if last_tick.elapsed() >= tick_rate {
                        sender
                            .send(Event::Tick)
                            .expect("failed to send terminal event");
                        last_tick = Instant::now();
                    }
                }
            })
        };

        Self {
            sender,
            receiver,
            handler,
        }
    }

    pub fn next(&self) -> Result<Event> {
        Ok(self.receiver.recv()?)
    }
}
