package p

import kotlin.annotation.AnnotationTarget.FIELD

@Target(AnnotationTarget.PROPERTY) annotation class PAnn(val s: String)
@Target(FIELD) annotation class FAnn(val s: String)
@Target(AnnotationTarget.VALUE_PARAMETER) annotation class VAnn(val s: String)
@Target(AnnotationTarget.PROPERTY, AnnotationTarget.FIELD) annotation class PFAnn(val s: String)
@Target(kotlin.annotation.AnnotationTarget.FIELD, AnnotationTarget.VALUE_PARAMETER) annotation class FVAnn(val s: String)
annotation class DAnn(val s: String)

class C(@PAnn("c1‮") val a: Int, @FAnn("c2‮") val b: Int, @VAnn("c3‮") val c: Int, @PFAnn("c4‮") val d: Int, @FVAnn("c5‮") val e: Int, @DAnn("c6‮") val g: Int) {
    @PAnn("m1‮") val m1 = 1
    @FAnn("m2‮") val m2 = 1
    @PFAnn("m4‮") val m4 = 1
    @FVAnn("m5‮") val m5 = 1
    @DAnn("m6‮") val m6 = 1
    @FAnn("m7‮") var m7 = 1
    @FAnn("m8‮") lateinit var m8: String
    @FAnn("m9‮") @JvmField val m9 = 1
    @FAnn("m10‮") val m10 by lazy { 1 }
}
@PAnn("t1‮") val t1 = 1
@FAnn("t2‮") val t2 = 1
@PFAnn("t4‮") val t4 = 1
@FAnn("t5‮") const val t5 = 1
@FAnn("t6‮") private val t6 = 1
