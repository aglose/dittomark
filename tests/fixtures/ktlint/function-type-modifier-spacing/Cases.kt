package fixtures.fntypemodifier

val ok: suspend () -> Unit = {}
val noSpace: suspend() -> Unit = {}
val twoSpaces: suspend  () -> Unit = {}
val newline: suspend
() -> Unit = {}
val comment: suspend /* c */ () -> Unit = {}
val commentTight: suspend/* c */() -> Unit = {}
val receiver: suspend String.() -> Unit = {}
val receiverTight: suspend  String.() -> Unit = {}
val nullable: (suspend  () -> Unit)? = null
val nullableOuter: suspend  (() -> Unit)? = null

annotation class Ann

val annotated: @Ann () -> Unit = {}
val annotatedTwo: @Ann  () -> Unit = {}

fun param(block: suspend  () -> Unit, other: suspend() -> Int) {}

fun returns(): suspend  () -> Unit = {}

fun generic(list: List<suspend  () -> Unit>) {}

class C(val b: suspend  () -> Unit)

typealias Handler = suspend  (Int) -> Unit
