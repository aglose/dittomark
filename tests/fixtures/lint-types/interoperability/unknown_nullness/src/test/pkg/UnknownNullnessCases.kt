package test.pkg

import android.annotation.SuppressLint
import android.content.Context
import androidx.annotation.NonNull
import androidx.annotation.Nullable
import java.util.Locale

fun topLevelFun() = Locale.getDefault()

val topLevelVal = Locale.getDefault()

private fun privateTopFun() = Locale.getDefault()

internal fun internalTopFun() = Locale.getDefault()

fun explicitTopFun(): Locale = Locale.getDefault()

fun explicitNullableTopFun(): Locale? = Locale.getDefault()

val explicitTopVal: Locale = Locale.getDefault()

fun primitiveTopFun() = Integer.parseInt("1")

fun unitTopFun() {
    Locale.getDefault()
}

suspend fun suspendTopFun() = Locale.getDefault()

@Nullable
fun annotatedNullableFun() = Locale.getDefault()

@NonNull
fun annotatedNonNullFun() = Locale.getDefault()

fun listOfPlatform() = listOf(Locale.getDefault())

fun mapOfPlatform() = mapOf("k" to Locale.getDefault())

val lazyPlatform by lazy { Locale.getDefault() }

val customGetterOnly
    get() = Locale.getDefault()

fun knownNullableFromSdk(ctx: Context) = ctx.getSystemServiceName(String::class.java)

open class PublicApi {
    fun publicMethod() = Locale.getDefault()

    protected fun protectedMethod() = Locale.getDefault()

    internal fun internalMethod() = Locale.getDefault()

    private fun privateMethod() = Locale.getDefault()

    val publicProp = Locale.getDefault()

    protected val protectedProp = Locale.getDefault()

    private val privateProp = Locale.getDefault()

    var mutableProp = Locale.getDefault()

    fun withLocals() {
        val localVal = Locale.getDefault()
        fun localFun() = Locale.getDefault()
        class LocalClass {
            fun inLocalClass() = Locale.getDefault()
        }
        val anon = object : Runnable {
            override fun run() {}
            fun inAnon() = Locale.getDefault()
        }
        println(localVal.toString() + localFun() + LocalClass().inLocalClass() + anon)
    }

    @SuppressLint("UnknownNullness")
    fun suppressed() = Locale.getDefault()
}

internal class InternalClass {
    fun methodInInternal() = Locale.getDefault()
    val propInInternal = Locale.getDefault()
}

private class PrivateClass {
    fun methodInPrivate() = Locale.getDefault()
}

object PublicObject {
    fun objFun() = Locale.getDefault()
}

fun unannotatedJava() = java.util.Properties().getProperty("k")

fun nonNullAsserted() = Locale.getDefault()!!

fun safeCallPlatform(p: java.util.Properties?) = p?.getProperty("k")

fun elvisPlatform(p: java.util.Properties) = p.getProperty("k") ?: "fallback"

fun syntheticGetter(v: android.view.View) = v.tag

fun javaStaticField() = Locale.US
