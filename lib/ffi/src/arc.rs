mod arc_block;
mod arc_buffer;

use arc_block::*;
pub use arc_buffer::*;
use std::{
    alloc::Layout,
    marker::PhantomData,
    mem::{needs_drop, size_of},
    ops::Deref,
    ptr::write,
};

#[derive(Debug)]
#[repr(C)]
pub struct Arc<T> {
    block: ArcBlock,
    phantom: PhantomData<T>,
}

impl<T> Arc<T> {
    pub fn new(payload: T) -> Self {
        let mut block = if size_of::<T>() == 0 && !needs_drop::<T>() {
            ArcBlock::null()
        } else {
            ArcBlock::new(Layout::new::<T>())
        };

        unsafe { write(block.ptr_mut(), payload) };

        Self {
            block,
            phantom: PhantomData,
        }
    }
}

impl<T> From<T> for Arc<T> {
    fn from(payload: T) -> Self {
        Self::new(payload)
    }
}

impl<T> Deref for Arc<T> {
    type Target = T;

    fn deref(&self) -> &T {
        unsafe { &*self.block.ptr() }
    }
}

impl<T> Clone for Arc<T> {
    fn clone(&self) -> Self {
        Self {
            block: self.block.clone(),
            phantom: PhantomData,
        }
    }
}

impl<T> Drop for Arc<T> {
    fn drop(&mut self) {
        self.block.drop::<T>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::EinString;
    use std::cell::Cell;

    thread_local! {
        static DROP_COUNT: Cell<usize> = const { Cell::new(0) };
    }

    fn drop<T>(_: T) {}

    fn increment_drop_count() {
        DROP_COUNT.set(DROP_COUNT.get() + 1);
    }

    #[test]
    fn create() {
        Arc::new(0);
    }

    #[test]
    fn clone() {
        let arc = Arc::new(0);
        drop(arc.clone());
        drop(arc);
    }

    #[test]
    fn load_payload() {
        assert_eq!(*Arc::new(42), 42);
    }

    #[test]
    fn drop_box() {
        let arc = Arc::new(Box::new(42));
        drop(arc.clone());
        assert_eq!(**arc, 42);
    }

    #[test]
    fn drop_vector() {
        let arc = Arc::new(vec![1, 2, 3]);
        drop(arc.clone());
        assert_eq!(*arc, [1, 2, 3]);
    }

    #[test]
    fn drop_string() {
        #[repr(C)]
        struct Payload {
            number: usize,
            string: EinString,
        }

        let arc = Arc::new(Payload {
            number: 8,
            string: "foo".into(),
        });
        drop(arc.clone());
        assert_eq!(arc.number, 8);
        assert_eq!(arc.string, "foo".into());
    }

    #[test]
    fn drop_payload_once() {
        struct Payload(#[allow(dead_code)] usize);

        impl Drop for Payload {
            fn drop(&mut self) {
                increment_drop_count();
            }
        }

        let arc = Arc::new(Payload(42));
        assert_eq!(DROP_COUNT.get(), 0);
        drop(arc.clone());
        assert_eq!(DROP_COUNT.get(), 0);
        drop(arc);
        assert_eq!(DROP_COUNT.get(), 1);
    }

    mod zero_sized {
        use super::*;

        #[test]
        fn create() {
            Arc::new(());
        }

        #[test]
        fn clone() {
            let arc = Arc::new(());
            drop(arc.clone());
            drop(arc);
        }

        #[test]
        #[allow(clippy::unit_cmp)]
        fn load_payload() {
            assert_eq!(*Arc::new(()), ());
        }

        #[test]
        fn align_payload() {
            #[repr(align(16))]
            struct Payload;

            assert!((&*Arc::new(Payload) as *const Payload).is_aligned());
        }

        #[test]
        fn drop_payload_once() {
            #[repr(align(16))]
            struct Payload;

            impl Drop for Payload {
                fn drop(&mut self) {
                    assert!((self as *const Self).is_aligned());
                    increment_drop_count();
                }
            }

            let arc = Arc::new(Payload);
            assert_eq!(DROP_COUNT.get(), 0);
            drop(arc.clone());
            assert_eq!(DROP_COUNT.get(), 0);
            drop(arc);
            assert_eq!(DROP_COUNT.get(), 1);
        }
    }
}
