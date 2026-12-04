package utility

class UtilityClassWithDefaultConstructor { // violation
    companion object {
        val C = 0
    }
}

class UtilityClassWithPrimaryConstructor1 constructor() { // violation
    companion object {
        val C = 0
    }
}

class UtilityClassWithPrimaryConstructor2() { // violation
    companion object {
        val C = 0
    }
}

@Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
class UtilityClassWithSecondaryConstructor { // violation
    constructor()

    companion object {
        val C = 0
    }
}

class UtilityClassWithEmptyCompanionObj { // violation
    companion object
}

@Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
open class OpenUtilityClass { // violation - utility class should be final
    internal constructor()

    companion object {
        val C = 0
    }
}

sealed class SealedParent {
    companion object {
        fun create(foo: Int?, bar: String?): SealedParent? =
            when {
                foo != null -> FooChild(foo)
                bar != null -> BarChild(bar)
                else -> null
            }
    }
}

data class FooChild(val foo: Int) : SealedParent()
data class BarChild(val bar: String) : SealedParent()

class UtilityClassWithPrimaryPrivateConstructorOk private constructor() {
    companion object {
        val C = 0
    }
}

class UtilityClassWithPrimaryInternalConstructorOk internal constructor() {
    companion object {
        val C = 0
    }
}

@Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
class UtilityClassWithSecondaryConstructorOk {
    private constructor()

    companion object {
        val C = 0
    }
}

@Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
class NoUtilityClassBecauseOfInterface : InterfaceWithCompanionObject {
    constructor()

    companion object {
        val C = 0
    }
}

open class UtilityClassesNegativeParent(val i: Int)
@Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
class NoUtilityClassBecauseOfInheritance : UtilityClassesNegativeParent {
    constructor(i: Int) : super(i)

    companion object {
        val C = 0
    }
}

class NoUtilityClasses {
    private val i = 0

    class EmptyClass1 {}
    class EmptyClass2

    @Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
    class ClassWithSecondaryConstructor {
        constructor()
    }

    class ClassWithInstanceFunc {

        fun f() {}

        companion object {
            val C = 0
        }
    }

    class ClassWithPrimaryConstructorParameter1(val i: Int) {

        companion object {
            val C = 0
        }
    }

    class ClassWithPrimaryConstructorParameter2 constructor(val i: Int) {

        companion object {
            val C = 0
        }
    }

    @Suppress("ConvertSecondaryConstructorToPrimary", "RedundantSuppression")
    class ClassWithSecondaryConstructorParameter {

        constructor(i: Int)

        companion object {
            val C = 0
        }
    }

    companion object {
        val C = 0
    }
}

interface InterfaceWithCompanionObject {
    companion object {
        val C = 0
    }
}

interface SomeInterface
class SomeImplementation : SomeInterface
class NotUtilityClass : SomeInterface by SomeImplementation() {
    // Issue#682 - Class with delegate is no utility class
    companion object {
        val C = 0
    }
}

@Retention(AnnotationRetention.SOURCE)
@StringDef(
    Gender.MALE,
    Gender.FEMALE
)
annotation class Gender {
    companion object {
        const val MALE = "male"
        const val FEMALE = "female"
    }
}

// ---- beyond the spec ----

/**
 * A documented utility class.
 */
class Documented {
    companion object {
        const val X = 1
    }
}

// A plain comment above
class Commented {
    companion object
}

@Deprecated("x")
public class Annotated {
    companion object
}

open class OpenWithPrivatePrimary private constructor() {
    companion object
}

open class OpenWithProtectedSecondary {
    protected constructor()
    companion object
}

open class OpenWithPublicCtor {
    constructor()
    companion object
}

open class OpenDefault {
    companion object
}

abstract class AbstractUtility {
    companion object
}

open class OpenWithPrivateCtorWithParams private constructor(i: Int) {
    companion object
}

open class OpenTwoSecondaries {
    private constructor(i: Int)
    private constructor()
    companion object
}

class TwoSecondaries {
    constructor(i: Int)
    constructor()
    companion object
}

class SecondaryWithParamsOnly {
    constructor(i: Int)
    companion object
}

class PublicExplicit public constructor() {
    companion object
}

class SecondaryPublicExplicit {
    public constructor()
    companion object
}

class WithInit {
    init {
        println("init")
    }
    companion object
}

class OnlyInit {
    init {
        println("init")
    }
}

class WithNamedCompanion {
    companion object Named
}

class TwoCompanions {
    companion object A
    companion object B
}

class WithObjectOnly {
    object NotCompanion
}

class CompanionAndObject {
    companion object
    object Other
}

class EmptyBody {}

class WithTypeParams<T> {
    companion object
}

data class DataUtility(val x: Int) {
    companion object
}

class DefaultParam(x: Int = 1) {
    companion object
}

enum class EnumUtility {
    ;
    companion object
}

enum class EnumWithEntries {
    A {
        companion object
    },
    B;
}

object ObjectHolder {
    class NestedInObject {
        companion object
    }
}

interface Holder {
    class NestedInInterface {
        companion object
    }
}

fun localHolder() {
    class LocalDefault {
        companion object
    }
    class LocalPrimary() {
        companion object
    }
    open class LocalOpenPrimary() {
        companion object
    }
    open class LocalOpenSecondary {
        constructor()
        companion object
    }
    class LocalSecondary {
        constructor()
        companion object
    }
}

val inLambda = {
    class LambdaPrimary() {
        companion object
    }
    open class LambdaOpenPrimary() {
        companion object
    }
}

val inObjectLiteral = object {
    fun f() {
        open class DeepOpen() {
            companion object
        }
    }
}

class InInitializer {
    init {
        open class InInitOpen() {
            companion object
        }
        class InInit() {
            companion object
        }
    }
    val p = run {
        open class InPropertyOpen() {
            companion object
        }
    }
}

fun withDefault(x: Any = object {
    fun g() {
        open class InDefaultOpen() {
            companion object
        }
    }
}) = x

@Suppress("UtilityClassWithPublicConstructor")
class SuppressedUtility {
    companion object
}

internal class InternalUtility {
    companion object
}

private class PrivateUtility {
    companion object
}

value class ValueUtility(val x: Int) {
    companion object
}

expect class ExpectUtility {
    companion object
}

class `Backticked Name` {
    companion object
}

fun interface FunInterface {
    fun f()
    companion object
}
