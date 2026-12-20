use core::pin::Pin;
use core::task::Context;
use core::task::Poll;

/// Output of the first of three futures to complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected3<First, Second, Third> {
    First(First),
    Second(Second),
    Third(Third),
}

/// Completes with the output of the first of three futures to complete, polling them in order. The others are left incomplete.
pub struct Select3<'f, First, Second, Third> {
    first: Pin<&'f mut First>,
    second: Pin<&'f mut Second>,
    third: Pin<&'f mut Third>,
}

/// Returns a future that completes with the output of the first of `first`, `second`, and `third` to complete, polling them in that order.
pub fn select3<'f, First, Second, Third>(first: Pin<&'f mut First>, second: Pin<&'f mut Second>, third: Pin<&'f mut Third>) -> Select3<'f, First, Second, Third>
where
    First: Future,
    Second: Future,
    Third: Future,
{
    Select3 {
        first,
        second,
        third,
    }
}

impl<First, Second, Third> Future for Select3<'_, First, Second, Third>
where
    First: Future,
    Second: Future,
    Third: Future,
{
    type Output = Selected3<First::Output, Second::Output, Third::Output>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(output) = self.first.as_mut().poll(context) {
            return Poll::Ready(Selected3::First(output));
        }

        if let Poll::Ready(output) = self.second.as_mut().poll(context) {
            return Poll::Ready(Selected3::Second(output));
        }

        if let Poll::Ready(output) = self.third.as_mut().poll(context) {
            return Poll::Ready(Selected3::Third(output));
        }

        Poll::Pending
    }
}

/// Output of the first of two futures to complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected2<First, Second> {
    First(First),
    Second(Second),
}

/// Completes with the output of the first of two futures to complete, polling them in order. The other is left incomplete.
pub struct Select2<'f, First, Second> {
    first: Pin<&'f mut First>,
    second: Pin<&'f mut Second>,
}

/// Returns a future that completes with the output of the first of `first` and `second` to complete, polling them in that order.
pub fn select2<'f, First, Second>(first: Pin<&'f mut First>, second: Pin<&'f mut Second>) -> Select2<'f, First, Second>
where
    First: Future,
    Second: Future,
{
    Select2 { first, second }
}

impl<First, Second> Future for Select2<'_, First, Second>
where
    First: Future,
    Second: Future,
{
    type Output = Selected2<First::Output, Second::Output>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(output) = self.first.as_mut().poll(context) {
            return Poll::Ready(Selected2::First(output));
        }

        if let Poll::Ready(output) = self.second.as_mut().poll(context) {
            return Poll::Ready(Selected2::Second(output));
        }

        Poll::Pending
    }
}

/// Output of the first of four futures to complete.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Selected4<First, Second, Third, Fourth> {
    First(First),
    Second(Second),
    Third(Third),
    Fourth(Fourth),
}

/// Completes with the output of the first of four futures to complete, polling them in order. The others are left incomplete.
pub struct Select4<'f, First, Second, Third, Fourth> {
    first: Pin<&'f mut First>,
    second: Pin<&'f mut Second>,
    third: Pin<&'f mut Third>,
    fourth: Pin<&'f mut Fourth>,
}

/// Returns a future that completes with the output of the first of `first`, `second`, `third`, and `fourth` to complete, polling them in that order.
pub fn select4<'f, First, Second, Third, Fourth>(first: Pin<&'f mut First>, second: Pin<&'f mut Second>, third: Pin<&'f mut Third>, fourth: Pin<&'f mut Fourth>) -> Select4<'f, First, Second, Third, Fourth>
where
    First: Future,
    Second: Future,
    Third: Future,
    Fourth: Future,
{
    Select4 {
        first,
        second,
        third,
        fourth,
    }
}

impl<First, Second, Third, Fourth> Future for Select4<'_, First, Second, Third, Fourth>
where
    First: Future,
    Second: Future,
    Third: Future,
    Fourth: Future,
{
    type Output = Selected4<First::Output, Second::Output, Third::Output, Fourth::Output>;

    fn poll(mut self: Pin<&mut Self>, context: &mut Context<'_>) -> Poll<Self::Output> {
        if let Poll::Ready(output) = self.first.as_mut().poll(context) {
            return Poll::Ready(Selected4::First(output));
        }

        if let Poll::Ready(output) = self.second.as_mut().poll(context) {
            return Poll::Ready(Selected4::Second(output));
        }

        if let Poll::Ready(output) = self.third.as_mut().poll(context) {
            return Poll::Ready(Selected4::Third(output));
        }

        if let Poll::Ready(output) = self.fourth.as_mut().poll(context) {
            return Poll::Ready(Selected4::Fourth(output));
        }

        Poll::Pending
    }
}

#[cfg(test)]
mod test {
    use core::future::pending;
    use core::future::ready;
    use core::pin::pin;

    use crate::select::Selected2;
    use crate::select::Selected3;
    use crate::select::Selected4;
    use crate::select::select2;
    use crate::select::select3;
    use crate::select::select4;
    use crate::test_support::block_on;

    fn assert_send<T: Send>(_: &T) {}

    #[test]
    fn selects_first_ready() {
        let first = pin!(pending::<u8>());
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));

        assert_eq!(block_on(select3(first, second, third)), Selected3::Second(2));
    }

    #[test]
    fn prefers_earlier_future() {
        let first = pin!(ready(1u8));
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));

        assert_eq!(block_on(select3(first, second, third)), Selected3::First(1));
    }

    #[test]
    fn selects_third() {
        let first = pin!(pending::<u8>());
        let second = pin!(pending::<u16>());
        let third = pin!(ready(3u32));

        assert_eq!(block_on(select3(first, second, third)), Selected3::Third(3));
    }

    #[test]
    fn future_is_send() {
        let first = pin!(ready(1u8));
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));
        let future = select3(first, second, third);

        assert_send(&future);
        assert_eq!(block_on(future), Selected3::First(1));
    }

    #[test]
    fn future_is_send_with_non_send_outputs() {
        let first = pin!(async { core::ptr::null::<u8>() });
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));
        let future = select3(first, second, third);

        assert_send(&future);
        assert_eq!(block_on(future), Selected3::First(core::ptr::null::<u8>()));
    }

    #[test]
    fn selects_first_ready_of_two() {
        let first = pin!(pending::<u8>());
        let second = pin!(ready(2u16));

        assert_eq!(block_on(select2(first, second)), Selected2::Second(2));
    }

    #[test]
    fn prefers_earlier_of_two() {
        let first = pin!(ready(1u8));
        let second = pin!(ready(2u16));
        let future = select2(first, second);

        assert_send(&future);
        assert_eq!(block_on(future), Selected2::First(1));
    }

    #[test]
    fn selects_first_ready_of_four() {
        let first = pin!(pending::<u8>());
        let second = pin!(pending::<u16>());
        let third = pin!(pending::<u32>());
        let fourth = pin!(ready(4u64));

        assert_eq!(block_on(select4(first, second, third, fourth)), Selected4::Fourth(4));
    }

    #[test]
    fn prefers_earlier_of_four() {
        let first = pin!(pending::<u8>());
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));
        let fourth = pin!(ready(4u64));
        let future = select4(first, second, third, fourth);

        assert_send(&future);
        assert_eq!(block_on(future), Selected4::Second(2));
    }

    #[test]
    fn selects_first_and_third_of_four() {
        let first = pin!(ready(1u8));
        let second = pin!(ready(2u16));
        let third = pin!(ready(3u32));
        let fourth = pin!(ready(4u64));

        assert_eq!(block_on(select4(first, second, third, fourth)), Selected4::First(1));

        let first = pin!(pending::<u8>());
        let second = pin!(pending::<u16>());
        let third = pin!(ready(3u32));
        let fourth = pin!(ready(4u64));

        assert_eq!(block_on(select4(first, second, third, fourth)), Selected4::Third(3));
    }
}
