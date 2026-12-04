@file:Suppress("UNUSED")

package adversarial

import kotlin.properties.Delegates

annotation class Ann(val value: String = "")
annotation class Fn(val f: kotlin.reflect.KClass<*>)

interface Shape {
    val Area: Int
    val String.Ext: Int
    var Mutable: Int
        get() = 1
        set(Value) {}
}

abstract class Base {
    abstract val Abstract_Name: Int
    protected open val _protectedOpen = 1
    internal val Internal_Name = 1
    @Ann("private") val Named_Private = 1
    @get:Ann private val Use_Site = 1
    @Ann private @Fn(Base::class) val _Mixed = 1
    private
    val Split_Modifier = 1
    public final override val Over_Ride: Int get() = 1
    var Private_Setter = 1
        private set
    var _privateSetter = 1
        private set
    val Private_Getter: Int
        private get() = 1
}

enum class Color(val Rgb: Int) {
    RED(1) {
        val In_Entry = 1
        override fun f() {
            val In_Entry_Fun = 1
        }
    },
    GREEN(2);

    val In_Enum = 1
    open fun f() {
        val In_Enum_Fun = 1
    }

    companion object {
        val In_Enum_Companion = 1
    }
}

annotation class WithBody {
    companion object {
        val In_Annotation_Companion = 1
    }
}

fun interface Runner {
    fun run()
}

data object Singleton {
    val In_Data_Object = 1
}

@JvmInline
value class Wrapper(val Raw: Int) {
    val Derived_Value: Int get() = Raw
}

sealed interface Node {
    val Node_Name: String

    class Leaf : Node {
        override val Node_Name = "leaf"
        val Leaf_Only = 1
    }
}

class Generic<T> {
    val <R> R.Generic_Ext: Int get() = 1
    val (() -> Unit).Fn_Ext: Int get() = 1
    val (String).Paren_Ext: Int get() = 1
    val String?.Nullable_Ext: Int get() = 1
    val Map<String, List<Int>>.Map_Ext: Int get() = 1
    val kotlin.String.Qualified_Ext: Int get() = 1
    val @Ann String.Annotated_Ext: Int get() = 1
    val T.T_Ext: Int get() = 1
    var Observed: Int by Delegates.observable(0) { _, Old, New ->
        val In_Delegate_Lambda = Old + New
    }
    lateinit
    var Late_Split: String
    val `Ünï code` = 1
    val `class` = 1
    val `Class` = 1
    val ___ = 1
    val __ = 1
    private val __private = 1
    private val _1 = 1
    private val _a = 1
    private val _ = 1
    private val `_` = 1
    val a = 1
    val aB_ = 1
    val é = 1
    val aé = 1
    val value = 1
    val field = 1
    val Data = 1
    val get = 1
    val Set = 1
    val Inner = 1; val Second_On_Line = 2
}

class Accessors {
    val Getter_Block: Int
        get() {
            val In_Getter = 1
            fun local() {
                val In_Getter_Local_Fun = 1
            }
            return In_Getter
        }

    @Ann(value = "x")
    val Annotated_Prop = listOf(1).map {
        val In_Initializer_Lambda = it
        In_Initializer_Lambda
    }

    fun withStrings(): String {
        val s = "prefix ${run { val In_Template_Property = 1; In_Template_Property }} suffix"
        return "outer ${run { val In_Template = 1; In_Template }} ${listOf(1).map { val In_Template_Lambda = it; In_Template_Lambda }}"
    }

    fun labels() {
        outer@ for (i in 1..2) {
            val In_Labeled_Loop = i
            inner@ while (true) {
                val In_Inner_Loop = i
                break@outer
            }
        }
        run block@{
            val In_Labeled_Lambda = 1
            return@block
        }
        do {
            val In_Do_While = 1
        } while (false)
    }

    fun control(x: Int): Int {
        if (x > 0) {
            val In_If = 1
        } else if (x < 0) {
            val In_Else_If = 1
        } else {
            val In_Else = 1
        }
        when (x) {
            1 -> {
                val In_When_Branch = 1
            }
            else -> run { val In_When_Else = 1 }
        }
        when {
            x > 1 -> { val In_Subjectless_When = 1 }
        }
        when (val Subject_Value = x) {
            1 -> { val In_Subject_When = 1 }
            else -> {}
        }
        val result = try {
            val In_Try_Of_Property = 1
            In_Try_Of_Property
        } catch (e: Exception) {
            val In_Catch_Of_Property = 2
            In_Catch_Of_Property
        } finally {
            val In_Finally_Of_Property = 3
        }
        return try {
            val In_Returned_Try = 1
            In_Returned_Try
        } catch (e: Exception) {
            val In_Returned_Catch = 2
            In_Returned_Catch
        } finally {
            val In_Returned_Finally = 3
        }
    }

    fun elvis(x: Int?): Int = x ?: run {
        val In_Elvis = 1
        In_Elvis
    }

    fun <T> T.extensionFunction() {
        val In_Extension_Fun = 1
    }

    infix fun plusOther(other: Accessors): Accessors {
        val In_Infix = 1
        return this
    }

    operator fun invoke() {
        val In_Operator = 1
    }

    fun anonymousFunctions() {
        val fn = fun() {
            val In_Anonymous_Of_Property = 1
        }
        listOf(1).forEach(fun(it: Int) {
            val In_Anonymous_Argument = it
        })
        (fun() {
            val In_Called_Anonymous = 1
        })()
    }

    fun objectLiterals() {
        listOf(1).forEach {
            object : Runnable {
                val In_Literal_In_Lambda = 1
                override fun run() {
                    val In_Literal_Fun = 1
                    listOf(1).forEach { val In_Literal_Fun_Lambda = it }
                }
            }.run()
        }
    }

    fun localDeclarations() {
        class Local {
            val In_Local_Class = 1
            fun f() {
                val In_Local_Class_Fun = 1
            }
        }
        fun nested() {
            fun deeper() {
                val In_Deeper = 1
            }
        }
        @Ann val Annotated_Local = 1
        @Suppress("UNUSED_VARIABLE") val Suppressed_Other_Local = 1
        @Suppress("VariableNaming") val Suppressed_Local = 1
        @Suppress("PropertyName") val Suppressed_Alias_Local = 1
        @Suppress("detekt:VariableNaming") val Suppressed_Prefixed = 1
        @Suppress("detekt.VariableNaming") val Suppressed_Dotted = 1
        @Suppress("all") val Suppressed_All = 1
        @Suppress("ALL") val Suppressed_Upper_All = 1
        @Suppress("detekt:all") val Suppressed_Detekt_All = 1
        @Suppress("detekt:PropertyName") val Suppressed_Prefixed_Alias = 1
        @SuppressWarnings("VariableNaming") val Suppressed_Warnings = 1
        @Suppress("variablenaming") val Suppressed_Lowercase = 1
        @Suppress("Other", "VariableNaming") val Suppressed_Second = 1
        val Typed_Local: Int = 1
        var Uninitialised: Int
        val /* comment */ After_Comment = 1
        val
        Next_Line = 1
        val Delegated_Local by lazy { val In_Local_Delegate = 1; In_Local_Delegate }
        val `Local Tick` = 1
        val `localTick` = 1
        val `_` = 1
        val _ = 1
        val __ = 1
        val x1 = 1; val X2 = 2; var X3 = 3
    }

    @Suppress("VariableNaming")
    fun suppressedFunction() {
        val In_Suppressed_Fun = 1
        listOf(1).forEach { val In_Suppressed_Lambda = it }
    }

    constructor(Param: Int) {
        val In_Secondary = Param
    }

    constructor(a: Int, b: Int) : this(run { val In_Delegation = a; In_Delegation }) {
        val In_Second_Secondary = b
    }

    init {
        val In_Init = 1
        run { val In_Init_Lambda = 1 }
    }
}

class Defaults(
    val Ctor_Val: Int = run { val In_Ctor_Default = 1; In_Ctor_Default },
    block: () -> Unit = { val In_Ctor_Lambda_Default = 1 },
) : Base() {
    override val Abstract_Name = run { val In_Override_Initializer = 1; In_Override_Initializer }
    override val Over_Ride: Int get() = 1

    fun defaults(
        a: Int = run { val In_Fun_Default = 1; In_Fun_Default },
        b: () -> Unit = { val In_Fun_Lambda_Default = 1 },
    ) = Unit
}

class SuperCall : Thread({ val In_Super_Call = 1 }) {
    val By_Call = Thread { val In_Thread_Lambda = 1 }
}

class Delegating(r: Runnable) : Runnable by (r.also { val In_Delegate_Expression = 1 })

@Suppress("VariableNaming")
class SuppressedClass {
    val In_Suppressed_Class = 1
    fun f() {
        val In_Suppressed_Class_Fun = 1
    }
}

@Ann
class Outer {
    inner class InnerClass {
        val In_Inner = 1
    }

    class NestedClass {
        val In_Nested = 1

        object DeepObject {
            val In_Deep_Object = 1
        }

        companion object Named {
            val In_Named_Companion = 1
            fun f() {
                val In_Named_Companion_Fun = 1
            }
        }
    }

    interface NestedInterface {
        val In_Nested_Interface: Int
        fun f() {
            val In_Interface_Default_Fun = 1
        }
    }
}

fun topLevelFunction() {
    val In_Top_Function = 1
    val o = object {
        val In_Property_Literal = 1
    }
    println(object {
        val In_Argument_Literal = 1
    })
}

fun expressionBody() = listOf(1).map { val In_Expression_Body = it; In_Expression_Body }

val topLevelProperty = run {
    val In_Top_Property = 1
    In_Top_Property
}

val topLevelGetter: Int
    get() {
        val In_Top_Getter = 1
        return In_Top_Getter
    }

typealias Alias = Outer
