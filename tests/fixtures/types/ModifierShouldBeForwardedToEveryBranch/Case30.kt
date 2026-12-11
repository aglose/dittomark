package case30

import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import branchruntime.*

class Screen {
    @Composable
    fun Member(state: Int, modifier: Modifier) {
        if (state == 0) LoadedContent(modifier) else LoadingContent()
    }
}

@androidx.compose.runtime.Composable
fun FullyQualified(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

@Composable
fun ExplicitUnit(state: Int, modifier: Modifier): Unit {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
}

@Composable
fun ReturnsValue(state: Int, modifier: Modifier): Int {
    if (state == 0) LoadedContent(modifier) else LoadingContent()
    return 1
}

@Composable
fun ExpressionBody(state: Int, modifier: Modifier) =
    if (state == 0) LoadedContent(modifier) else LoadingContent()

@Composable
fun ReturnedIf(state: Int, modifier: Modifier) {
    return if (state == 0) LoadedContent(modifier) else LoadingContent()
}

@Composable
fun BlockBranches(state: Int, modifier: Modifier) {
    if (state == 0) {
        LoadedContent(modifier)
    } else {
        EmptyContent()
        LoadingContent()
    }
}

@Composable
fun OtherName(state: Int, mod: Modifier) {
    if (state == 0) LoadedContent(mod) else LoadingContent()
}

@Composable
fun TwoModifiers(state: Int, first: Modifier, second: Modifier) {
    if (state == 0) LoadedContent(first) else LoadingContent()
}

@Composable
fun NullableModifier(state: Int, modifier: Modifier?) {
    if (state == 0) LoadedContent(modifier ?: Modifier) else LoadingContent()
}

@Composable
fun ParenthesizedArgument(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(modifier = (modifier)) else LoadingContent()
}

@Composable
fun NoElse(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(modifier)
}

@Composable
fun WhenWithEmptyBranch(state: Int, modifier: Modifier) {
    when (state) {
        0 -> LoadedContent(modifier)
        1 -> LoadingContent()
        else -> {}
    }
}

@Composable
fun SubjectlessWhen(state: Int, modifier: Modifier) {
    when {
        state == 0 -> LoadedContent(modifier)
        state == 1 -> LoadingContent()
        else -> Components.Loading()
    }
}

@Composable
fun SafeCall(state: Int, modifier: Modifier, components: Components?) {
    if (state == 0) LoadedContent(modifier) else components?.Loading()
}

@Composable
fun Parenthesized(state: Int, modifier: Modifier) {
    (if (state == 0) LoadedContent(modifier) else LoadingContent())
}

@Composable
fun ParenthesizedBranch(state: Int, modifier: Modifier) {
    if (state == 0) (LoadedContent(modifier)) else (LoadingContent())
}

@Composable
fun NestedChain(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(Modifier.padding().then(modifier).padding()) else LoadingContent(Modifier.padding().padding())
}

@Composable
fun NamedFirst(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(modifier = modifier, label = "x") else LoadedContent(label = "y")
}

@Composable
fun ThenNoArgs(state: Int, modifier: Modifier) {
    if (state == 0) LoadedContent(modifier) else LoadingContent(Modifier.then(Modifier))
}
