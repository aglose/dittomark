fun f(a: Boolean, b: Boolean, xs: List<Int>) {
    if (@Suppress("ComplexCondition") (a && b)) {}
    @Suppress("ComplexCondition") if (a && b) {}
    @Suppress("LabeledExpression") l@ for (x in xs) { break@l }
    xs.forEach @Suppress("LabeledExpression") { return@forEach }
    @Suppress("complexity") while (a || b) {}
    val o = @Suppress("LargeClass") object {}
    val g = @Suppress("CognitiveComplexMethod", "CyclomaticComplexMethod") fun() { if (a) {} }
    @Suppress("LargeClass") class Local
}
val top = @Suppress("CognitiveComplexMethod") fun(a: Boolean) { if (a) {} }
val top2 = @Suppress("LargeClass") object {}
