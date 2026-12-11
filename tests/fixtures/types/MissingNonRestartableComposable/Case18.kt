package case18

import androidx.compose.runtime.Composable

const val Label = "label"
val notConst = "label"

enum class Choice { First, Second }

object Components {
    @Composable
    fun Loaded(value: String) {}

    val nested = Nested

    object Nested {
        @Composable
        fun Render() {}
    }
}

class Host {
    @Composable
    fun Render(value: String) {}

    @Composable
    fun ImplicitThis(value: String) = Render(value)

    @Composable
    fun ExplicitThis(value: String) = this.Render(value)

    @Composable
    fun Labelled(value: String) = this@Host.Render(value)

    companion object {
        @Composable
        fun Make() {}
    }
}

open class OpenHost {
    @Composable
    fun FinalRender() {}

    @Composable
    open fun OpenRender() {}

    @Composable
    fun CallsFinal() = FinalRender()

    @Composable
    fun CallsOpen() = OpenRender()
}

@Composable
fun Content(value: String, other: String = "") {}

@Composable
fun Choose(choice: Choice) {}

@Composable
fun Nullable(value: String?) {}

@Composable
fun Number(value: Long) {}

@Composable
fun Named(value: String) = Content(value = value)

@Composable
fun Reordered(value: String, other: String) = Content(other = other, value = value)

@Composable
fun ConstArgument() = Content(Label)

@Composable
fun NonConstArgument() = Content(notConst)

@Composable
fun TemplateArgument(value: String) = Content("$value!")

@Composable
fun ConcatArgument() = Content("a" + "b")

@Composable
fun EnumArgument() = Choose(Choice.Second)

@Composable
fun NullArgument() = Nullable(null)

@Composable
fun NegativeArgument() = Number(-1L)

@Composable
fun ObjectReceiver() = Components.Loaded("x")

@Composable
fun NestedObjectReceiver() = Components.Nested.Render()

@Composable
fun PropertyObjectReceiver() = Components.nested.Render()

@Composable
fun CompanionReceiver() = Host.Make()

@Composable
fun PackageQualified(value: String) = case18.Content(value)

@Composable
fun ParameterDefault(value: String, other: String = value) = Content(value, other)

@Composable
fun ConstDefault(value: String = Label) = Content(value)

@Composable
fun EnumDefault(choice: Choice = Choice.First) = Choose(choice)

@Composable
fun LocalReceiver() {
    Host().Render("x")
}

@Composable
fun Host.ExtensionWrapper(value: String) = Render(value)

@Composable
fun Host.ExtensionThis(value: String) = this.Render(value)

@Composable
fun TrailingLambda() = Wrap {}

@Composable
fun Wrap(content: () -> Unit) {}

@Composable
fun <T> Generic(value: T) {}

@Composable
fun <T> GenericWrapper(value: T) = Generic(value)
