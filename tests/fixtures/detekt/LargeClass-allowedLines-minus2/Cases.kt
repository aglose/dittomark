fun plain() {}
fun cond(a: Boolean) { if (a) {} }
val o = object { fun inObj() {} }
interface Empty {}
interface NoBody
class Shared { val a = object {}; val b = object {} }
class Shared3 { val a = object {}; val b = object {}; val c = object {} }
class Nest { class N1 { class N2; class N3 } }
