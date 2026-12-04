package cases

fun getResult(): Pair<String, String> = TODO()

fun function() {
    val (_, status) = getResult()
    val (varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXDestructured, other) = getResult()
}

private val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolz = 3
private val thisVariableIsDefinitelyWayTooLongLongerThanEverythingAndShouldBeMuchShorter = 3

// Beyond the Spec.
val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzX = 1
val `varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolz` = 1
val `varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXTicked` = 1
val éééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé = 1
val ééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééééé = 1
val `😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀` = 1
val `😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀😀` = 1
val `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa😀` = 1
val `aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa😀` = 1
const val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXConst = 1
val String.varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXExtension: Int get() = 1

interface Base {
    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInInterface: Int
}

class Members : Base {
    override val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInInterface = 1
    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXMember = 1
    private var varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXPrivateVar = 1
    lateinit var varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXLate: String

    /** Documented. */
    @JvmField
    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXDocumented = 1

    @Suppress("VariableMaxLength")
    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXSuppressed = 1

    // A variable inside a property is never visited.
    val initialised = run {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInInitializer = 1
        1
    }
    val lazily by lazy {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInDelegate = 1
        1
    }
    val getter: Int
        get() {
            val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInGetter = 1
            return 1
        }
    val literal = object {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInLiteral = 1
    }

    fun function(varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXParameter: Int) {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXLocal = 1
        val nested = run {
            val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInLocalInitializer = 1
            1
        }
        val (a, b) = run {
            val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInDestructuringInitializer = 1
            1 to 2
        }
        run {
            val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInLambda = 1
        }
        when (val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXSubject = 1) {
            else -> Unit
        }
        for (varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXLoop in listOf(1)) Unit
        listOf(1).forEach { varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXLambdaParameter -> Unit }
        val obj = object {
            val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInLocalLiteral = 1
        }
    }

    fun returned() = object {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInReturnedLiteral = 1
    }

    companion object {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInCompanion = 1
        const val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXConstInCompanion = 1
    }
}

object Obj {
    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInObject = 1
}

enum class E {
    ENTRY {
        val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInEntry = 1
    };

    val varThatIsExactly64LettersLongWhichYouMightNotWantToBelieveInLolzXInEnum = 1
}
