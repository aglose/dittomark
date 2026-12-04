package fixtures.stringliteralduplication

@Suppress("unused")
class A
@Suppress("unused")
class B
@Suppress("unused")
class C

@Deprecated("annotated")
val mixed1 = "annotated"
@Deprecated("annotated")
val mixed2 = "x"

val four = "amet" + "amet" + "amet"
val three = "ame" + "ame" + "ame"
val accents3 = "ééé" + "ééé" + "ééé"
val accents4 = "éééé" + "éééé" + "éééé"
val emoji = "😀😀" + "😀😀" + "😀😀"
val prefixed = $$"abc" + $$"abc" + $$"abc"
