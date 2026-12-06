package test.pkg

import org.jetbrains.uast.UCallExpression
import org.jetbrains.uast.kotlin.KotlinUCallExpression
import org.jetbrains.uast.kotlin.KotlinSimpleImpl
import org.jetbrains.uast.kotlin.KotlinBinaryOperators
import org.jetbrains.uast.kotlin.KotlinPostfixOperators
import org.jetbrains.uast.kotlin.BaseKotlinUastResolveProviderService
import org.jetbrains.uast.kotlin.kinds.KotlinSpecialExpressionKinds
import org.jetbrains.uast.java.JavaUCallExpression
import org.jetbrains.uast.java.JavaUastLanguagePlugin
import org.jetbrains.uast.java.JavaUDeclarationsExpression
import org.jetbrains.kotlin.descriptors.ClassDescriptor
import org.jetbrains.kotlin.descriptors.Modality
import org.jetbrains.kotlin.descriptors.Visibility
import org.jetbrains.kotlin.descriptors.Visibilities
import org.jetbrains.kotlin.descriptors.EffectiveVisibility
import org.jetbrains.kotlin.descriptors.annotations.AnnotationUseSiteTarget
import org.jetbrains.kotlin.load.java.descriptors.JavaMethodDescriptor
import org.jetbrains.kotlin.resolve.BindingContext
import org.jetbrains.kotlin.resolve.ImportPath
import org.jetbrains.kotlin.resolve.jvm.checkers.DalvikIdentifierUtils
import org.jetbrains.kotlin.types.KotlinType
import org.jetbrains.kotlin.types.TypeUtils

fun helperReturningFe10(): ClassDescriptor = TODO()

class UastPos {
    val prop: KotlinUCallExpression? = null
    fun paramOnly(a: KotlinUCallExpression) {}
    fun retType(): KotlinUCallExpression? = null
    fun bodyCases(x: Any, ok1: JavaUastLanguagePlugin, ok2: BaseKotlinUastResolveProviderService, ok3: JavaUDeclarationsExpression) {
        val local: KotlinUCallExpression? = null
        val k1 = KotlinUCallExpression::class
        val k2 = KotlinUCallExpression::class.java
        val kOk = JavaUastLanguagePlugin::class.java
        val c1 = x is KotlinUCallExpression
        val c2 = x as? JavaUCallExpression
        val ctor = KotlinSimpleImpl()
        val op = KotlinBinaryOperators.IN + KotlinPostfixOperators.INC + KotlinSpecialExpressionKinds.KIND
        when (x) {
            is KotlinSimpleImpl -> Unit
            is UCallExpression -> Unit
        }
    }

    @Suppress("UastImplementation")
    fun suppressed(x: Any) {
        val c = x is KotlinUCallExpression
    }
}

class Fe10Pos {
    fun paramCases(d: ClassDescriptor, jm: JavaMethodDescriptor, bc: BindingContext, t: KotlinType) {
        val k1 = ClassDescriptor::class
        val k2 = ClassDescriptor::class.java
        val c1 = (d as Any) is ClassDescriptor
        val c2 = (d as Any) as? JavaMethodDescriptor
        val h = helperReturningFe10()
        val r = TypeUtils.getType()
        val ref1 = KotlinType::isMarkedNullable
        val ref2 = t::isMarkedNullable
        val n = t.isMarkedNullable()
        val copy = d
        when (d as Any) {
            is BindingContext -> Unit
        }
        fun localFun(p: ClassDescriptor) {}
    }

    fun allowedCases(m: Modality, vis: Visibility, target: AnnotationUseSiteTarget, ip: ImportPath) {
        val v1 = Visibilities.Public
        val v2 = EffectiveVisibility.Public
        val v3 = DalvikIdentifierUtils.check()
        val k1 = Modality::class.java
        val k2 = ImportPath::class.java
    }

    @Suppress("KotlincFE10")
    fun suppressed(d: ClassDescriptor) {
        val r = TypeUtils.getType()
    }
}
