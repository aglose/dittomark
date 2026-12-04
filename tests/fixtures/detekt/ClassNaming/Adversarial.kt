package adversarial

annotation class Ann(val f: () -> Unit = {})

// Names.
class `A`
class `a b`
class A1b2
class a
object `Quoted Object`
class Ａ
class É
class data
class value
class open
class Data
object companion
interface inner
class sealed
class annotation
class /* comment */ after_comment
class
    on_next_line
/* é */ class after_unicode
	class tab_indented
class Generic_one<T>
class generic_two<in T, out R> where T : Any
class With_ctor(val x: Int)
class with_super : Any()
class with_private_ctor private constructor()
internal sealed interface sealed_interface
private data object data_object
data object DataObject
expect class expect_class
actual class actual_class
external class external_class
abstract class abstract_class
open class open_class
enum class enum_class
inline class inline_class(val x: Int)
@JvmInline value class value_class(val x: Int)
public final class public_final

// Containers the visitor passes through.
val inRun = run { class in_run }
val inLazy by lazy { class in_lazy; 1 }
var withAccessors: Int = 1
    get() { class in_getter; return field }
    set(v) { class in_setter; field = v }
val Int.extProp: Int get() { object in_ext_getter; return 1 }
fun String.ext() { class in_ext }
fun exprLambda() = { class in_expr_lambda }
fun defaultArg(a: Int = run { class in_default; 1 }) {}
@Ann({ class in_fun_annotation }) fun annotatedFun() {}
@Ann({ class in_class_annotation }) class AnnotatedClass
@Ann({ class in_property_annotation }) val annotatedProp = 1
typealias Alias = String

fun local() {
    fun inner() { class in_inner }
    val a = fun() { class in_anon_fun }
    listOf(1).forEach { class in_foreach }
    if (true) { class in_if } else { class in_else }
    when (1) { 1 -> { class in_when } else -> { object in_when_else } }
    try { class in_try } catch (e: Exception) { class in_catch } finally { class in_finally }
    for (i in 1..2) { class in_for }
    while (false) { class in_while }
    do { class in_do } while (false)
    label@ { class in_labeled_lambda }
    val s = "${ run { class in_template; 1 } }"
    interface local_interface
    data class local_data(val x: Int)
    enum class local_enum { a }
    annotation class local_annotation
    sealed class local_sealed
    abstract class local_abstract
    @Suppress("x") class local_suppressed_other
    @Deprecated("") object local_annotated_object
    private class local_private
    open class local_open
    inner class local_inner
    value class local_value(val x: Int)
    fun interface local_fun_interface { fun run() }
    object : Any() { inner class in_statement_literal }
    val o = object : Any() { }
    val p = object { val q = object { } }
    run {
        class in_nested_lambda
        run { object in_deeper_lambda }
    }
    return
    class after_return
}

// Suppression.
@Suppress("ClassNaming")
fun suppressedFun() { class in_suppressed_fun }
@Suppress("ClassName")
val suppressedProp = run { class in_suppressed_prop }
@SuppressWarnings("ClassNaming")
class suppressed_warnings
@Suppress("detekt.ClassNaming")
class suppressed_detekt_dot
@Suppress("detekt:ClassNaming")
class suppressed_detekt_colon
@Suppress("all")
class suppressed_all
@Suppress("ALL")
class suppressed_all_upper
@Suppress("classnaming")
class suppressed_lowercase
@Suppress("UNUSED", "ClassNaming")
class suppressed_second
@Suppress("ClassNaming ")
class suppressed_trailing_space
@Suppress("EnumNaming")
class suppressed_wrong_rule
fun viaLocal() {
    @Suppress("ClassNaming") class local_suppressed
    @Suppress("ClassNaming") val v = run { class in_suppressed_local_val }
}
