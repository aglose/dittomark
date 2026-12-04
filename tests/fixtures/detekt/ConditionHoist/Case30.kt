object Modifier

@Composable
fun Column(
    modifier: Modifier = Modifier,
    content: @Composable () -> Unit,
) {
    content()
}

interface ColumnScope

@Composable
fun ScopedColumn(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit,
) {
    val scope = object : ColumnScope {
    }
    scope.content()
}

@Composable
fun DesignColumn(
    content: @Composable () -> Unit,
) {
    content()
}

@Composable
fun AppTheme(
    content: @Composable () -> Unit,
) {
    content()
}

@Composable
fun Text(value: String) {
}

@Composable
fun Icon() {
}

@Composable
fun ListItem(
    headlineContent: @Composable () -> Unit,
    trailingContent: @Composable () -> Unit,
) {
    headlineContent()
    trailingContent()
}

@Composable
fun AnimatedVisibility(
    visible: Boolean,
    content: @Composable () -> Unit,
) {
    if (visible) {
        content()
    }
}

@Composable
fun <T> Items(
    items: List<T>,
    itemContent: @Composable (T) -> Unit,
) {
    items.forEach { itemContent(it) }
}

@Composable
fun BasicTextField(
    decorationBox: @Composable (innerTextField: @Composable () -> Unit) -> Unit,
) {
    decorationBox {}
}

interface PaddingValues

@Composable
fun Scaffold(
    content: @Composable (PaddingValues) -> Unit,
) {
    content(object : PaddingValues {
    })
}

interface BoxWithConstraintsScope {
    val maxWidth: Int
    val shouldShow: Boolean
    fun shouldShow(): Boolean
}

@Composable
fun BoxWithConstraints(
    content: @Composable BoxWithConstraintsScope.() -> Unit,
) {
    val scope = object : BoxWithConstraintsScope {
        override val maxWidth: Int = 0
        override val shouldShow: Boolean = false
        override fun shouldShow(): Boolean = false
    }
    scope.content()
}
