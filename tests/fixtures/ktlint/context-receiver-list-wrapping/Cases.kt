package cases

context(A, B) fun a() {}

context(A, B)
fun b() {}

context(A) // comment
fun c() {}

context(SomeVeryLongContextReceiverName, AnotherVeryLongContextReceiverName, Third)
fun d() {}

context(SomeVeryLongContextReceiverNameWithTypes<FirstTypeArgument, SecondTypeArgument>)
fun e() {}

fun f(g: context(A) () -> Unit) {}

val h: context(A) () -> Unit = {}

context(a: A) fun i() {}

context(someVeryLongContextParameterName: SomeVeryLongType, another: AnotherVeryLongType)
fun j() {}

context(a: SomeVeryLongContextParameterTypeName<FirstTypeArgument, SecondTypeArgument>)
fun k() {}

class L {
    context(A)
    val m: Int get() = 1
}

context(A) class N
