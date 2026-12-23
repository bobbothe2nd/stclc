use core::{
    cell::UnsafeCell,
    hint::spin_loop,
    mem::ManuallyDrop,
    ops::Deref,
    sync::atomic::{AtomicU8, Ordering},
};

union Storage<T, F> {
    init: ManuallyDrop<F>,
    value: ManuallyDrop<T>,
}

#[repr(C)]
pub struct LazyLock<T, F: FnOnce() -> T = fn() -> T> {
    storage: UnsafeCell<Storage<T, F>>,
    state: AtomicU8,
}

impl<T, F: FnOnce() -> T> LazyLock<T, F> {
    const UNINIT: u8 = 0;
    const INITIALIZING: u8 = 1;
    const INIT: u8 = 2;

    pub const fn new(init: F) -> Self {
        Self {
            state: AtomicU8::new(Self::UNINIT),
            storage: UnsafeCell::new(Storage {
                init: ManuallyDrop::new(init),
            }),
        }
    }

    fn get(&self) -> &T {
        if self.state.load(Ordering::Acquire) != Self::INIT {
            self.initialize();
        }

        unsafe { &(*self.storage.get()).value }
    }

    fn initialize(&self) {
        if self
            .state
            .compare_exchange(
                Self::UNINIT,
                Self::INITIALIZING,
                Ordering::Relaxed,
                Ordering::Relaxed,
            )
            .is_ok()
        {
            let init = unsafe { &mut (*self.storage.get()).init };
            let init = unsafe { ManuallyDrop::take(init) };

            let value = init();

            unsafe {
                self.storage.get().cast::<T>().write(value);
            }

            self.state.store(Self::INIT, Ordering::Release);
        } else {
            while self.state.load(Ordering::Acquire) != Self::INIT {
                spin_loop();
            }
        }
    }
}

impl<T, F: FnOnce() -> T> Deref for LazyLock<T, F> {
    type Target = T;

    fn deref(&self) -> &T {
        self.get()
    }
}

impl<T, F: FnOnce() -> T> Drop for LazyLock<T, F> {
    fn drop(&mut self) {
        if *self.state.get_mut() == Self::INIT {
            unsafe {
                ManuallyDrop::drop(&mut self.storage.get_mut().value);
            }
        }
    }
}

unsafe impl<T: Send, F: FnOnce() -> T + Send> Send for LazyLock<T, F> {}
unsafe impl<T: Send + Sync, F: FnOnce() -> T + Send> Sync for LazyLock<T, F> {}
