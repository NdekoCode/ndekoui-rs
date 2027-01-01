//! A small task that talks with the component that started it. It has the place of the scripts the
//! web edition runs in the page: it is sent what it needs, and it sends back what it hears.

use std::any::Any;
use std::collections::VecDeque;
use std::task::{Poll, Waker};

use crate::state::{CopyValue, spawn};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EvalError {
    /// The other side is gone.
    Finished,
    /// What came is not of the type asked for.
    Unsupported,
}

#[derive(Default)]
struct Line {
    values: VecDeque<Box<dyn Any>>,
    waiting: Option<Waker>,
    is_closed: bool,
}

impl Line {
    fn wake(&mut self) {
        if let Some(waiting) = self.waiting.take() {
            waiting.wake();
        }
    }
}

/// One side of the talk: `send` goes to the other side, `recv` waits for what it sends.
#[derive(Clone, Copy, PartialEq)]
pub struct Script {
    said: CopyValue<Line>,
    heard: CopyValue<Line>,
}

impl Script {
    /// Starts `work` with its side of the talk, and gives the other one.
    pub fn run<F>(work: impl FnOnce(Script) -> F) -> Self
    where
        F: Future<Output = ()> + 'static,
    {
        let here = Self {
            said: CopyValue::new(Line::default()),
            heard: CopyValue::new(Line::default()),
        };
        let there = Self {
            said: here.heard,
            heard: here.said,
        };
        let working = work(there);
        spawn(async move {
            working.await;
            there.close();
        });
        here
    }

    fn close(&self) {
        for line in [self.said, self.heard] {
            if let Ok(mut line) = line.try_write() {
                line.is_closed = true;
                line.wake();
            }
        }
    }

    pub fn send<T: Any>(&self, value: T) -> Result<(), EvalError> {
        let line = self.said.try_write();
        let mut line = line.map_err(|_| EvalError::Finished)?;
        if line.is_closed {
            return Err(EvalError::Finished);
        }
        line.values.push_back(Box::new(value));
        line.wake();
        Ok(())
    }

    /// Something waits to be received, or nothing will ever come.
    pub fn has_heard(&self) -> bool {
        let heard = self.heard.try_read();
        heard.map_or(true, |line| line.is_closed || !line.values.is_empty())
    }

    pub async fn recv<T: Any>(&self) -> Result<T, EvalError> {
        let heard = self.heard;
        let value = std::future::poll_fn(move |context| {
            let Ok(mut line) = heard.try_write() else {
                return Poll::Ready(None);
            };
            if let Some(value) = line.values.pop_front() {
                return Poll::Ready(Some(value));
            }
            if line.is_closed {
                return Poll::Ready(None);
            }
            line.waiting = Some(context.waker().clone());
            Poll::Pending
        });
        let value = value.await.ok_or(EvalError::Finished)?;
        let value = value.downcast::<T>();
        value
            .map(|value| *value)
            .map_err(|_| EvalError::Unsupported)
    }

    /// The one answer of a script that gives only one.
    pub async fn join<T: Any>(self) -> Result<T, EvalError> {
        self.recv().await
    }
}
