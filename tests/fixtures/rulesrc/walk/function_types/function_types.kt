// Issue 78: a function type holds its context receivers; its receiver is a type reference.
val i: context(Ctx) Recv.(Foo) -> Ret = x
val j: suspend context(Ctx) (Foo) -> Ret = x
val k: (A) -> B? = x
val l: ((A) -> B)? = x
val m: A & Any = x
