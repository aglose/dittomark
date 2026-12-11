package case22

import androidx.compose.runtime.Composable

interface Shape {
    companion object : Shape
}

class Named {
    companion object Factory
}

class Holder {
    object Nested
    companion object
}

object Top {
    object Inner
}

@Composable
fun Takes(value: Any) {}

@Composable
fun TakesFactory(value: Named.Factory) {}

@Composable
fun A1() = Takes(Shape.Companion)

@Composable
fun A2() = Takes(Named.Factory)

@Composable
fun A3() = TakesFactory(Named.Factory)

@Composable
fun A4() = Takes(Holder.Nested)

@Composable
fun A5() = Takes(Top.Inner)

@Composable
fun A6() = Takes(Holder.Companion)

@Composable
fun A7() = Takes(Holder)

@Composable
fun A8() = Takes(Top)

@Composable
fun A9() = Takes(case22.Top)

@Composable
fun A10() = Takes(case22.Top.Inner)

@Composable
fun A11() = TakesFactory(Named)

@Composable
fun A12() = Takes(Named)
