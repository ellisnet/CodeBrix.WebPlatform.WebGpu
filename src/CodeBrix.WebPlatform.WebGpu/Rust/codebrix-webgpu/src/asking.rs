//! When the browser may be asked for WebGPU ([`may_ask`]): the one wait in front of every request
//! for an adapter.
//!
//! A PAGE THAT ARRIVES ALREADY DRAWN was drawn when the application was built, on a machine that
//! cannot know what the visitor's browser has. In the browser the application draws the same page
//! again in its own memory and is attached to the elements on screen, which only works when it drew
//! THE SAME page: the page without an answer. So the browser is asked only once the application is
//! attached, and on the machine that draws the pages never. Both are the platform's
//! `attach::attached()`, which is ready at once on every other page and in every other program.

use codebrix_webplatform_types::attach::attached;

/// Waits until the application is attached to its page, and for ever where there is nobody to ask
/// (`somebody_to_ask` is false): a program outside a browser that draws a component - the unit test
/// of an application, for example - keeps the page in its "no answer yet" state.
pub(crate) async fn may_ask(somebody_to_ask: bool) {
    attached().await;
    if !somebody_to_ask {
        std::future::pending::<()>().await;
    }
}

#[cfg(test)]
mod tests {
    use std::pin::pin;
    use std::task::Poll;

    use super::may_ask;
    use crate::test_page::{Attaching, Poller};

    #[test]
    fn the_browser_may_be_asked_at_once_when_nothing_is_being_attached() {
        //Arrange
        let asker = Poller::default();

        //Act
        let polled = asker.poll(pin!(may_ask(true)));

        //Assert
        assert_eq!(polled, Poll::Ready(()));
    }

    #[test]
    fn the_browser_is_not_asked_before_the_application_is_attached() {
        //Arrange
        let asker = Poller::default();
        let attaching = Attaching::begin();
        let mut waiting = pin!(may_ask(true));

        //Act
        let while_attaching = asker.poll(waiting.as_mut());
        let woken_early = asker.woken();
        drop(attaching);
        let woken = asker.woken();
        let attached = asker.poll(waiting.as_mut());

        //Assert
        assert_eq!((while_attaching, woken_early), (Poll::Pending, 0));
        assert_eq!((attached, woken), (Poll::Ready(()), 1));
    }

    #[test]
    fn where_there_is_nobody_to_ask_the_wait_never_ends() {
        //Arrange
        let asker = Poller::default();
        let attaching = Attaching::begin();
        let mut waiting = pin!(may_ask(false));

        //Act
        let while_attaching = asker.poll(waiting.as_mut());
        drop(attaching);
        let attached = asker.poll(waiting.as_mut());

        //Assert
        assert_eq!((while_attaching, attached), (Poll::Pending, Poll::Pending));
    }
}
