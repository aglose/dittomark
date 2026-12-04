package cases

val inTemplate = "${ /* TODO: in a template */ 1 }"
val inTemplateLine = "${
    // TODO: line comment in a template
    1
}"
val nested = 1 /* outer /* TODO: nested */ still outer */
val nestedAfter = 1 /* outer /* inner */ TODO: after the inner one */

fun freeDocs() {
    /** TODO: a doc comment on a statement */
    println()
    val x = listOf(/** TODO: a doc comment in arguments */ 1)
    println(x) /** TODO: a doc comment trailing a statement */
}

/**
 * TODO: summary
 * @suppress TODO: in a suppress tag
 * @sample TODO: in a sample tag
 * @constructor TODO: constructor section
 * @property TODO: property without a name
 */
class Documented

/** @property x TODO: first */ /** TODO: second doc on the line */
class TwoDocs(val x: Int)

/**
 * ```
 * TODO: in a code block
 * ```
 *     TODO: indented code
 * `TODO: code span`
 * [TODO: link]
 */
fun withCode() = Unit

/*** TODO: three stars */
/**/ // TODO: after an empty block comment
/**TODO: no space*/
/*TODO: no space block*/
//TODO: no space line
///TODO: three slashes
/// TODO: three slashes and a space

@Suppress("ForbiddenComment")
val suppressedTemplate = "${ /* TODO: in a suppressed template */ 1 }"

@Suppress("ForbiddenComment")
fun suppressedDefault(a: Int = /* TODO: in a default value */ 1) = a

fun typeArguments(): List</* TODO: in type arguments */ Int> = emptyList()

fun <T> constraints() where T : Any /* TODO: in a where clause */, T : Comparable<T> = Unit

val unterminated = 1 /* TODO: unterminated at the end of the file
