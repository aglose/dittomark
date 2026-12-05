package cases

fun a(someVeryLongParameterNameThatIsReallyLongIndeed: SomeVeryLongTypeName) {}

fun b(
    someVeryLongParameterNameThatIsReallyLongIndeed: SomeVeryLongTypeNameThatGoesOn,
    x: Int,
) {}

fun c(
    x: Int = someVeryLongFunctionNameThatIsCalledHere(argumentNumberOne, two),
) {}

fun d(
    x: Int = someVeryLongFunctionNameThatIsCalledHereWithMore + argumentNumberOne,
) {}

fun e(
    someVeryLongParameterNameThatIsReallyLongIndeedAndThenSome: Int,
) {}

fun f(
    g: (SomeVeryLongTypeNameNumberOne, SomeVeryLongTypeNameNumberTwo) -> Unit,
) {}

class H(
    val someVeryLongPropertyNameThatIsReallyLongIndeed: SomeVeryLongTypeName,
)

fun i(
    @Ann
    someVeryLongParameterNameThatIsReallyLongIndeed: SomeVeryLongTypeName,
) {}

fun j(
    /** doc */ someVeryLongParameterNameThatIsReallyLongIndeed: SomeTypeName,
) {}

val someVeryLongPropertyNameThatIsReallyLongIndeedAndThenSome: SomeTypeName = x

val k: SomeVeryLongTypeNameThatIsReallyLongIndeed = someVeryLongFunctionCall(1)

val l = someVeryLongFunctionNameThatIsCalledHere(argumentNumberOne, argumentTwo)

val m = someVeryLongFunctionNameThatIsCalledHere + argumentNumberOne + argument2

val SomeVeryLongReceiverTypeName.someVeryLongExtensionPropertyName: Int get() = 1

fun n() {
    val someVeryLongLocalVariableNameThatIsReallyLongIndeed: SomeTypeName = x
}

fun o(
    g: (
        SomeVeryLongTypeNameNumberOneThatIsVeryVeryLongIndeedYesYes,
        Int,
    ) -> Unit,
) {}

private inline fun vertices(color: (Int) -> Color): Vertices = Vertices(VertexMode.Triangles, positions)

fun q(f: (Int, (Long) -> Unit) -> String?): Int = 1
