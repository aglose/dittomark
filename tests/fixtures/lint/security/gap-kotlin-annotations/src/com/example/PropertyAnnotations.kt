package com.example

import android.content.Context.MODE_WORLD_READABLE
import android.content.Context.MODE_WORLD_WRITEABLE

@Target(AnnotationTarget.PROPERTY)
annotation class OnlyProperty(val v: Int)

@Target(AnnotationTarget.FIELD)
annotation class OnlyField(val v: Int)

@Target(AnnotationTarget.FIELD, AnnotationTarget.PROPERTY)
annotation class FieldOrProperty(val v: Int)

annotation class Default(val v: Int)

@OnlyProperty(MODE_WORLD_READABLE) val top1 = 1
@OnlyField(MODE_WORLD_READABLE) val top2 = 1
@Default(MODE_WORLD_READABLE) val top3 = 1
@Unresolved(MODE_WORLD_READABLE) val top4 = 1
@java.lang.Deprecated @Default(MODE_WORLD_WRITEABLE) val top5 = 1

class Props(@Default(MODE_WORLD_READABLE) val ctorProp: Int, @OnlyField(MODE_WORLD_WRITEABLE) val ctorField: Int, @Default(MODE_WORLD_READABLE) plain: Int) {
    @OnlyProperty(MODE_WORLD_READABLE) val p1 = 1
    @OnlyField(MODE_WORLD_READABLE) val p2 = 1
    @FieldOrProperty(MODE_WORLD_READABLE) val p3 = 1
    @Default(MODE_WORLD_READABLE) val p4 = 1
    @field:Default(MODE_WORLD_READABLE) val p5 = 1
    @get:Default(MODE_WORLD_READABLE) val p6 = 1
    @Unresolved(MODE_WORLD_READABLE) val p7 = 1
    @Default(MODE_WORLD_READABLE) val p8 get() = 1
    @Default(MODE_WORLD_WRITEABLE) lateinit var p9: String
    @delegate:Default(MODE_WORLD_READABLE) val p10 by lazy { 1 }
    @Default(MODE_WORLD_WRITEABLE) const val p11 = 1
    val p12 = 1
        @Default(MODE_WORLD_READABLE) get
    @Default(MODE_WORLD_READABLE) fun f() {
        @Default(MODE_WORLD_WRITEABLE) val local = 1
        @Unresolved(MODE_WORLD_READABLE) val local2 = 1
        @Default(MODE_WORLD_READABLE) fun localFun() {}
    }
}

@Default(MODE_WORLD_READABLE) class AnnotatedClass
@Default(MODE_WORLD_READABLE) object AnnotatedObject
@Default(MODE_WORLD_READABLE) typealias AnnotatedAlias = Int
enum class AE { @Default(MODE_WORLD_READABLE) X }
