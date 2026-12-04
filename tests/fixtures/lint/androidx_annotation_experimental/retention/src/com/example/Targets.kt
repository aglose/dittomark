package com.example

// Not annotation classes: the compiler rejects these, lint still looks.
@RequiresOptIn
object Obj

@RequiresOptIn
val prop = 1

class C {
    @RequiresOptIn
    fun member(@RequiresOptIn x: Int) {
        @RequiresOptIn
        val local = 1
    }

    @RequiresOptIn
    var field = 0
}

@RequiresOptIn
interface I

@RequiresOptIn
enum class E { @RequiresOptIn A, B }

@RequiresOptIn
@[Retention(AnnotationRetention.BINARY)]
annotation class Bracketed

@get:Retention(AnnotationRetention.BINARY)
@RequiresOptIn
annotation class UseSite

@RequiresOptIn
@Target(AnnotationTarget.CLASS)
@Retention(AnnotationRetention.BINARY)
annotation class Third

@RequiresOptIn
@Retention(AnnotationRetention.BINARY)
@Retention(AnnotationRetention.SOURCE)
annotation class FirstWins

@RequiresOptIn
@Retention(value = AnnotationRetention.SOURCE)
annotation class NamedValue

@RequiresOptIn
@Retention(other = AnnotationRetention.BINARY)
annotation class OtherName
