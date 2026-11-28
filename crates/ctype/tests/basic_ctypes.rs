#![expect(dead_code)]

use ctype::ctype;

type Cint = ctype!(int);
type Cstr = ctype!(const char*);
type CstrPtr = ctype!(const const char *restrict *const);
type CulonglongPtr = ctype!(unsigned long long*);
type DoubleRedirect = ctype!(int**);

type VolatileRestrict = ctype!(int volatile restrict *);
type RestrictConst = ctype!(const int *restrict);
type GroupedDeclarator = ctype!(int *(*)(char*));

type Callback = ctype!(int (*)(const char*, int*));
type Nested = ctype!(void (*)(int*, void (*)(char*)));
type Variadic = ctype!(void * (int, ...));

type FuncPtrPtr = ctype!(int (**)(int, int));

type Func0 = ctype!(void(void));
type Func1 = ctype!(void (*)(void));
type Func2 = ctype!(void * (*[3])(void));
type Func3 = ctype!(int(*(void))[3]);
type Func4 = ctype!(int * (const int, int *restrict));

type Arr0 = ctype!(int[10]);
type Arr1 = ctype!(int * [10]);
type Arr2 = ctype!(int (*)[10]);

type ArrMultiD = ctype!(int(*[3])[4]);
type ArrFunc = ctype!(int(*[5])(int));
type Cslice = ctype!(int[]);

type Ptr0 = ctype!(const int*);
type Ptr1 = ctype!(int *const);
type Ptr2 = ctype!(volatile int*);
type Ptr3 = ctype!(int * restrict);

type Cbool = ctype!(_Bool);

#[cfg(feature = "c_atomic")]
type AtomicI32 = ctype!(_Atomic int32_t);
#[cfg(feature = "c_atomic")]
type AtomicI32Ptr = ctype!(_Atomic int32_t*);
#[cfg(feature = "c_atomic")]
type AtomicFuncPtrPtr = ctype!(_Atomic(int32_t (*)(int32_t)));
#[cfg(all(feature = "stclc", feature = "c_atomic"))]
type AtomicInt = ctype!(_Atomic int);
