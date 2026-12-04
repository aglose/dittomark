package q

annotation class Ann(val v: String)

@Target(AnnotationTarget.FIELD)
annotation class FieldAnn(val v: String)

@Target(AnnotationTarget.FIELD, AnnotationTarget.VALUE_PARAMETER)
annotation class FieldParam(val v: String)

@Target(AnnotationTarget.PROPERTY, AnnotationTarget.VALUE_PARAMETER)
annotation class PropParam(val v: String)

@Target(AnnotationTarget.VALUE_PARAMETER)
annotation class ParamOnly(val v: String)

class H(
    @Ann("/sdcard/a") val a: Int,
    @Ann("/sdcard/b") b: Int,
    @param:Ann("/sdcard/c") val c: Int,
    @field:Ann("/sdcard/d") val d: Int,
    @property:Ann("/sdcard/e") val e: Int,
    @FieldParam("/sdcard/f") val f: Int,
    @FieldParam("/sdcard/g") g: Int,
    @PropParam("/sdcard/h") val h: Int,
    @ParamOnly("/sdcard/i") val i: Int,
    @get:Ann("/sdcard/j") val j: Int,
)
