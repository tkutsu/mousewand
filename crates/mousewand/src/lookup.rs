//! Finds the window under the cursor as each trigger press goes down, on a
//! thread of its own, so an action that's still running never delays it.
//! Over a window with gestures off, the press goes straight to the app; over
//! the others, the gesture acts on the window it started over.

use std::sync::Arc;
use std::sync::mpsc::Receiver;
use std::thread;

use mousewand_backend::{Backend, Target};
use mousewand_core::Config;
use mousewand_input::Input;

pub enum Ask {
    /// The trigger went down: the press's id.
    Press(u64),
    /// The config changed.
    Config(Box<Config>),
}

/// Answers every press. `found` gets the window of a press with gestures
/// before the input thread hears it may start one, so it always comes
/// before that press's gesture.
pub fn spawn(
    asks: Receiver<Ask>,
    backend: Arc<dyn Backend>,
    mut config: Config,
    input: Input,
    found: impl Fn(Target) + Send + 'static,
) -> anyhow::Result<()> {
    thread::Builder::new().name("lookup".into()).spawn(move || {
        for ask in asks {
            let press = match ask {
                Ask::Press(press) => press,
                Ask::Config(new) => {
                    config = *new;
                    continue;
                }
            };
            let target = backend.pointer_target().unwrap_or_else(|e| {
                log::warn!("can't find the window under the cursor: {e:#}");
                Target::default()
            });
            let class = target.window.as_ref().map_or("", |w| w.class.as_str());
            let gestures = config.enabled_for(class);
            match gestures {
                true => found(target),
                false => log::debug!("gestures are off over {class:?}"),
            }
            input.decide(press, gestures);
        }
    })?;
    Ok(())
}
