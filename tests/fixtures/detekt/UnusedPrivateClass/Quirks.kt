package quirks

import kotlin.reflect.KClass

// Used only as a receiver type: detekt registers a function's return type, never its receiver.
private class OnlyReceiver
fun OnlyReceiver.ext() = Unit
val OnlyReceiver.prop: Int get() = 1

// Used only in a `when` branch: `is T` there is no KtIsExpression.
private class OnlyWhenIs
fun whenIs(a: Any) = when (a) {
    is OnlyWhenIs -> 1
    else -> 2
}

private class OnlyTypeAlias
typealias Alias = OnlyTypeAlias

private class OnlyBound
fun <T : OnlyBound> bounded(t: T) = t
fun <T> bounded2(t: T) where T : OnlyBound = t

private class InNullableGeneric
val a1: List<List<InNullableGeneric>?> = emptyList()

private class NullableArgument
val a2: List<NullableArgument?> = emptyList()

private class DeepArgument
val a3: Map<String, List<Set<DeepArgument>>> = emptyMap()

private class NullableOuterGeneric<T>
val a4: List<NullableOuterGeneric<Int>?> = emptyList()

private class DoubleNullable
val a5: DoubleNullable?? = null

private class ParenthesizedType
val a6: (ParenthesizedType) = TODO()

private class ParenthesizedNullable
val a7: (ParenthesizedNullable)? = null

private class AnnotatedType
val a8: @Suppress("x") AnnotatedType = TODO()

private class QualifiedType
val a9: quirks.QualifiedType = TODO()

private class FunctionReceiverType
val b1: FunctionReceiverType.() -> Unit = {}

private class FunctionParameterType
val b2: (FunctionParameterType) -> Unit = {}

private class NamedFunctionParameterType
val b3: (p: NamedFunctionParameterType) -> Unit = {}

private class FunctionReturnType
val b4: () -> FunctionReturnType = TODO()

private class NullableFunctionParameter
val b5: ((NullableFunctionParameter?) -> Unit)? = null

private class NullableFunctionReturn
val b6: (() -> NullableFunctionReturn?)? = null

private class SuspendFunctionReturn
val b7: suspend () -> SuspendFunctionReturn = TODO()

private class NestedFunctionType
val b8: (() -> (Int) -> NestedFunctionType)? = null

private class NullableNestedFunctionParam
val b9: List<((NullableNestedFunctionParam) -> Unit)?> = emptyList()

private class AliasFunctionReturn
typealias F1 = () -> AliasFunctionReturn

private class AliasFunctionParameter
typealias F2 = (AliasFunctionParameter) -> Unit

private class AliasFunctionReceiver
typealias F3 = AliasFunctionReceiver.() -> Unit

private class AliasGeneric
typealias F4 = List<AliasGeneric>

private class StarProjected<T>
fun star(clazz: KClass<*>, s: List<*>) = Unit

private class InProjection
val c1: Comparable<in InProjection> = TODO()

private class OutNullableProjection
val c2: List<out OutNullableProjection?> = TODO()

private class IntersectionLeft
fun <T> inter(t: T & Any, u: IntersectionLeft & Any) = Unit

private class DestructuredType
fun destructure(p: Pair<Any, Any>) {
    val (d: DestructuredType, e) = p
}

private class GetterType
val g1 get(): GetterType = TODO()

private class SetterType
var s1: Any
    get() = 1
    set(value: SetterType) {}

private class CatchType
fun catching() = try { 1 } catch (e: CatchType) { 2 }

private class ForType
fun looping(l: List<Any>) { for (x: ForType in l) {} }

private class LambdaParameterType
val l1 = { x: LambdaParameterType -> x }

private class LambdaDestructuredType
val l2 = { (x: LambdaDestructuredType, y): Pair<Any, Any> -> x }

private class AnonymousFunctionReturn
val f1 = fun(): AnonymousFunctionReturn = TODO()

private class AnonymousFunctionReceiver
val f2 = fun AnonymousFunctionReceiver.() = Unit

private class SuperTypeArgument
class Sub1 : Comparable<SuperTypeArgument> { override fun compareTo(other: SuperTypeArgument) = 0 }

private interface DelegatedSuper
class Sub2(d: Any) : DelegatedSuper by TODO()

private interface ObjectSuper
object Obj : ObjectSuper

private open class LiteralSuper
val o1 = object : LiteralSuper() {}

private class CallTypeArgument
val t1 = listOf<CallTypeArgument>()

private class NestedCallTypeArgument
val t2 = mapOf<String, List<NestedCallTypeArgument>>()

private class CastType
fun cast(a: Any) = a as CastType

private class SafeCastGeneric
fun cast2(a: Any) = a as? List<SafeCastGeneric>

private class IsType
fun isType(a: Any) = a is IsType

private class NotIsType
fun notIsType(a: Any) = a !is NotIsType

private class ClassLiteral
val k1 = ClassLiteral::class

private class QualifiedClassLiteral
val k2 = quirks.QualifiedClassLiteral::class

private class ConstructorReference
val k3 = ::ConstructorReference

private class MemberReference { fun m() = 1 }
val k4 = MemberReference::m

private class lowerCaseReference { fun m() = 1 }
val k5 = lowerCaseReference::m

private class lowerCaseCall
val k6 = lowerCaseCall()

private class lowerCaseQualifier { companion object { val X = 1 } }
val k7 = lowerCaseQualifier.X

private class UpperQualifier { companion object { val X = 1 } }
val k8 = UpperQualifier.X

private class SafeQualifier { companion object { val X = 1 } }
val k9 = SafeQualifier?.X

private class QualifiedCall
val q1 = quirks.QualifiedCall()

private class `Backticked Class`
val q2 = `Backticked Class`()

private class BacktickedUse
val q3: `BacktickedUse` = TODO()

private class BacktickedGenericUse<T>
val q4: `BacktickedGenericUse`<Int> = TODO()

private class BacktickedReference
val q5 = `BacktickedReference`::class

private class BacktickedCallable
val q6 = ::`BacktickedCallable`

private annotation class UsedAnnotation
@UsedAnnotation class WithAnnotation

private annotation class QualifiedAnnotation
@quirks.QualifiedAnnotation class WithQualifiedAnnotation

private annotation class ArgsAnnotation(val x: Int)
@ArgsAnnotation(1) class WithArgsAnnotation

private annotation class GenericAnnotation<T>
@GenericAnnotation<Int> class WithGenericAnnotation

private annotation class TargetAnnotation
class WithTarget(@field:TargetAnnotation val x: Int)

private annotation class ExpressionAnnotation
fun annotated() = @ExpressionAnnotation { 1 }

private annotation class BracketAnnotation
@[BracketAnnotation] class WithBracket

private class SelfUse {
    fun copy(): SelfUse = this
}

private class NameInString
val str = "NameInString ${1}"

private class NameInComment // NameInComment

private class PlainReference
val r1 = listOf(PlainReference)

private class ContextReceiver
val cr: context(ContextReceiver) () -> Unit = TODO()

private class VarargType
fun va(vararg x: VarargType) = Unit

private class DefaultValueOnly
fun dv(x: Any = DefaultValueOnly) = x

private class GenericFunReceiver
fun List<GenericFunReceiver>.ext2() = Unit

private class PropertyDelegateType
val pd by lazy<PropertyDelegateType> { TODO() }

private class ThisQualifier {
    fun x() = this@ThisQualifier
}

private class ImportedName
