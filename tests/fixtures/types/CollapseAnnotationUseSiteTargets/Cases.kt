package collapseann

@Target(AnnotationTarget.PROPERTY, AnnotationTarget.FIELD, AnnotationTarget.PROPERTY_GETTER)
annotation class PropFieldGet(val v: Int = 0)

@Target(
    AnnotationTarget.PROPERTY,
    AnnotationTarget.FIELD,
    AnnotationTarget.PROPERTY_GETTER,
    AnnotationTarget.VALUE_PARAMETER,
)
annotation class AllTargets(val name: String = "")

@Target(AnnotationTarget.PROPERTY, AnnotationTarget.FIELD)
annotation class PropField

annotation class NoTarget

class Demo(
    // Primary ctor val -> property, field, get, param
    @property:AllTargets("a")
    @field:AllTargets("a")
    @get:AllTargets("a")
    @param:AllTargets("a")
    val ctorValAll: Int,

    // Primary ctor var -> property, field, get, param, setparam
    @property:AllTargets
    @field:AllTargets
    @get:AllTargets
    @param:AllTargets
    @setparam:AllTargets
    var ctorVarAll: Int,

    // Primary ctor var missing @setparam -> should NOT report
    @property:AllTargets
    @field:AllTargets
    @get:AllTargets
    @param:AllTargets
    var ctorVarMissingSetParam: Int,

    // Primary ctor non-property param -> not reported
    @param:AllTargets
    regularParam: Int,
) {
    // Val with backing field + getter -> property, field, get
    @property:PropFieldGet(1)
    @field:PropFieldGet(1)
    @get:PropFieldGet(1)
    val valAll: Int = 1

    // Different args -> NOT collapsed
    @property:PropFieldGet(1)
    @field:PropFieldGet(2)
    @get:PropFieldGet(1)
    val diffArgs: Int = 1

    // Missing one target -> NOT collapsed
    @property:PropFieldGet
    @field:PropFieldGet
    val missingGet: Int = 1

    // Val without backing field (custom getter) -> only property + get
    @property:PropFieldGet
    @get:PropFieldGet
    val noFieldVal: Int
        get() = 1

    // Var with setter -> property, field, get, setparam (for AllTargets)
    @property:AllTargets
    @field:AllTargets
    @get:AllTargets
    @setparam:AllTargets
    var varAll: Int = 1

    // Only 1 expected target (when no backing field & PropField only targets property + field) -> size == 1 -> NOT reported
    @property:PropField
    val singleTarget: Int
        get() = 1

    // Delegated property -> excluded
    @property:PropFieldGet
    @get:PropFieldGet
    val delegated: Int by lazy { 1 }

    // Default @Target (no @Target annotation) -> targets include property, field, get, value_parameter
    @property:NoTarget
    @field:NoTarget
    @get:NoTarget
    val noTargetVal: Int = 1
}

@JvmRecord
data class Rec(
    @property:AllTargets
    @field:AllTargets
    @get:AllTargets
    @param:AllTargets
    val x: Int,
)

// Const val & @JvmField
object ConstHolder {
    @property:PropFieldGet
    @field:PropFieldGet
    @get:PropFieldGet
    const val C: Int = 1

    @property:PropFieldGet
    @field:PropFieldGet
    @JvmField
    val jf: Int = 1

    @field:PropFieldGet
    @JvmField
    val jfFieldOnly: Int = 1
}

@Suppress("CollapseAnnotationUseSiteTargets")
class Suppressed {
    @property:PropFieldGet
    @field:PropFieldGet
    @get:PropFieldGet
    val x: Int = 1
}
