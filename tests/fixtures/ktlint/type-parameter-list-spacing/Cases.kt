package fixtures.typeparams

annotation class Inject

class Ok<T>(val t: T)

class Before <T>(val t: T)

class After<T> (val t: T)

class AfterNewline<T>
(val t: T)

class Ctor<T> constructor(val t: T)

class CtorTwo<T>  constructor(val t: T)

class CtorNewline<T>
constructor(val t: T)

class Annotated<T> @Inject constructor(val t: T)

class AnnotatedTwo<T>  @Inject constructor(val t: T)

class Body<T> {
}

class BodyTight<T>{
}

class BodyTwo<T>  {
}

class BodyNewline<T>
{
}

class Super<T> : Any()

class Where<T> where T : Any {
}

interface Iface <T>

interface IfaceBody<T>  {
}

class Inside< T >(val t: T)

class InsideMulti<
    T,
    R,
>(val t: T, val r: R)

class InsideMultiBad< T,
    R >(val t: T, val r: R)

class Commented<T> /* c */ (val t: T)

typealias Alias<T> = List<T>

typealias AliasBefore <T> = List<T>

typealias AliasAfter<T>  = List<T>

typealias AliasNewline<T>
= List<T>

fun <T> ok(t: T) = t

fun<T> tight(t: T) = t

fun  <T> twoBefore(t: T) = t

fun <T>tightAfter(t: T) = t

fun <T>  twoAfter(t: T) = t

fun
<T> newlineBefore(t: T) = t

fun <T>
newlineAfter(t: T) = t

fun <T>/* c */ commentAfter(t: T) = t

fun /* c */ <T> commentBefore(t: T) = t

fun < T > inside(t: T) = t

fun <T> T.ext() = this

fun <T>T.extTight() = this

val <T> T.prop: Int get() = 1

val < T > T.propInside: Int get() = 1

class Outer {
    fun <T>  member(t: T) = t

    inner class Inner <T>
}
