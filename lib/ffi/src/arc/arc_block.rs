use std::{
    alloc::{alloc, dealloc, Layout},
    mem::size_of,
    ptr::{addr_of, drop_in_place, null, NonNull},
    sync::atomic::{fence, AtomicUsize, Ordering},
};

const INITIAL_COUNT: usize = 0;

#[derive(Debug)]
#[repr(C)]
pub struct ArcBlock {
    pointer: *const u8,
}

#[repr(C)]
struct ArcInner {
    count: AtomicUsize,
    payload: (),
}

impl ArcBlock {
    pub fn new(layout: Layout) -> Self {
        unsafe {
            let pointer = alloc(Self::inner_layout(layout)) as *mut ArcInner;

            (*pointer).count = AtomicUsize::new(INITIAL_COUNT);

            Self {
                pointer: addr_of!((*pointer).payload) as *const u8,
            }
        }
    }

    pub fn null() -> Self {
        Self { pointer: null() }
    }

    pub fn ptr<T>(&self) -> *const T {
        if size_of::<T>() == 0 {
            NonNull::dangling().as_ptr()
        } else {
            unsafe { addr_of!((*self.inner_pointer()).payload) as *const T }
        }
    }

    pub fn ptr_mut<T>(&mut self) -> *mut T {
        self.ptr::<T>() as *mut T
    }

    pub fn is_null(&self) -> bool {
        self.pointer.is_null()
    }

    fn is_static(&self) -> bool {
        self.pointer as usize & 1 == 1
    }

    fn inner(&self) -> &ArcInner {
        unsafe { &*self.inner_pointer() }
    }

    fn inner_pointer(&self) -> *const ArcInner {
        (unsafe { (self.pointer as *const usize).offset(-1) } as usize & !1) as *const ArcInner
    }

    fn inner_layout(layout: Layout) -> Layout {
        Layout::new::<AtomicUsize>()
            .extend(layout)
            .unwrap()
            .0
            .pad_to_align()
    }

    pub fn clone(&self) -> Self {
        if !self.pointer.is_null() && !self.is_static() {
            self.inner().count.fetch_add(1, Ordering::Relaxed);
        }

        Self {
            pointer: self.pointer,
        }
    }

    pub fn drop<T>(&mut self) {
        if self.pointer.is_null() || self.is_static() {
            return;
        }

        if self.inner().count.fetch_sub(1, Ordering::Release) == INITIAL_COUNT {
            fence(Ordering::Acquire);

            unsafe {
                drop_in_place(self.ptr_mut::<T>());

                // This layout is expected not to be used.
                dealloc(
                    self.inner_pointer() as *mut u8,
                    Layout::from_size_align(1, 1).unwrap(),
                )
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create() {
        ArcBlock::new(Layout::from_size_align(1, 1).unwrap());
    }

    #[test]
    fn create_null() {
        ArcBlock::null();
    }

    #[test]
    fn get_pointer_of_null() {
        #[repr(align(16))]
        struct Payload;

        let mut block = ArcBlock::null();

        assert!(block.ptr::<Payload>().is_aligned());
        assert!(!block.ptr::<Payload>().is_null());
        assert_eq!(block.ptr_mut::<Payload>() as *const _, block.ptr());
    }

    #[test]
    fn clone() {
        ArcBlock::new(Layout::from_size_align(1, 1).unwrap()).clone();
    }

    #[test]
    fn drop() {
        ArcBlock::new(Layout::from_size_align(1, 1).unwrap()).drop::<u8>();
    }

    #[test]
    fn drop_twice() {
        let mut arc = ArcBlock::new(Layout::from_size_align(1, 1).unwrap());
        arc.clone().drop::<u8>();
        arc.drop::<u8>();
    }
}
