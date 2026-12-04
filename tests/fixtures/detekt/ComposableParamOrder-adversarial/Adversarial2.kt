package adv2

@Composable
fun RawDefault(
    text: String = """
abc
  def
""",
    title: Int,
) {}

@Composable
fun BlankLineInside(
    text: String = listOf(

        1,
    ).toString(),
    title: Int,
) {}

@Composable
fun DeepIndent(
                text: String = "",
    title: Int,
) {}

@Suppress("ComposableParamOrder")
@Composable
fun Suppressed(a: Int = 1, b: Int) {}

class Ctor {
    @Suppress("ComposableParamOrder")
    @Composable constructor(a: Int = 1, b: Int)
}

@Composable
fun Emoji(a: String = "😀", b: Int) {}

@Composable
fun WhitespaceUnicode(
 text: String = "",
 title: Int,
) {}
