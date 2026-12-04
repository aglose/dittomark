package p

annotation class Ann(val v: String)

@Target(AnnotationTarget.FIELD)
annotation class FieldAnn(val v: String)

@Ann("/sdcard/fun")
fun f(@Ann("/sdcard/param") x: String = "/sdcard/default") {
    println(x)
}

class C(val p: String = "/sdcard/ctor", q: String = "/sdcard/plain") {
    @Ann("/sdcard/prop") val a = 1
    @field:Ann("/sdcard/field") val b = 1
    @get:Ann("/sdcard/get") val b2 = 1
    @property:Ann("/sdcard/property") val b3 = 1
    @FieldAnn("/sdcard/fieldtarget") val c = 1
    init { println("/sdcard/init") }
    fun m(@Ann("/data/data/p") y: Int) {
        @Ann("/data/data/local") val z = "/data/data/z"
    }
}

class D(val p: String = "/sdcard/d") : Base("/sdcard/super") {
    init { println("/sdcard/dinit") }
}

class E private constructor(val p: String = "/sdcard/private") : Base("/sdcard/esuper")

class G(val p: String = "/sdcard/g", val r: Int) : Base("/sdcard/gsuper") {
    init { println("/sdcard/ginit") }
}

open class Base(s: String)

val o = object : Base("/sdcard/obj") {}

@JvmInline value class V(val s: String = "/sdcard/value") {
    init { println("/sdcard/vinit") }
}

annotation class AnnDefault(val s: String = "/sdcard/anndefault")

typealias T = @Ann("/sdcard/type") String

fun g(@Ann(v = "/sdcard/named") y: Int): List<@Ann("/sdcard/typearg") String> = listOf("/sdcard/expr")

@Target(AnnotationTarget.PROPERTY, AnnotationTarget.FIELD)
annotation class Both(val v: String)

@Target(AnnotationTarget.FIELD, AnnotationTarget.VALUE_PARAMETER)
annotation class FieldParam(val v: String)

@Both("/sdcard/both") val top1 = 1
@FieldParam("/sdcard/fieldparam") val top2 = 1
@FieldAnn("/sdcard/top3") var top3 = 1

class H(@FieldAnn("/sdcard/hctor") val h: Int, @FieldParam("/sdcard/hparam") val h2: Int)
