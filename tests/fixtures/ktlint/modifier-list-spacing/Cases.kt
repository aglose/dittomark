package fixtures.modifierlist

annotation class Ann

annotation class Other(val v: String = "")

private  fun twoSpaces() = 1

private	fun tab() = 1

private
fun newline() = 1

internal  inline  fun two() = 1

@Ann fun annotationSameLine() = 1

@Ann  fun annotationTwoSpaces() = 1

@Ann
fun annotationNewline() = 1

@Ann

fun annotationBlankLine() = 1

@Ann  @Other fun twoAnnotations() = 1

@Ann

@Other
fun twoAnnotationsBlank() = 1

@Ann private  fun mixed() = 1

@Ann /* c */ private fun commentAfterAnnotation() = 1

private /* c */  inline fun commentBetween() = 1

private /* c */
inline fun commentNewline() = 1

@Ann // eol
fun eolComment() = 1

@Ann
// separate
fun separateComment() = 1

@[Ann Other]  fun bracketed() = 1

@Other("x")  private fun withArgs() = 1

class C @Ann  private constructor(private  val x: Int) {
    private  val y = 1

    protected  open fun z() {}

    inline fun <reified  T> r() {}

    @Ann  var v = 1
        private  set
}

fun params(vararg  xs: Int, @Ann  y: Int) {}

val projection: List<out  Int> = listOf()

val ft: suspend  () -> Unit = {}

enum class E {
    @Ann  A,
    B,
}

data  class D(val a: Int)

abstract  class Abs

context(x: String)  fun ctx() = 1

context(x: String)
fun ctxOk() = 1

context(x: String) @Ann fun ctxAnn() = 1

fun local() {
    @Ann  val a = 1
}
