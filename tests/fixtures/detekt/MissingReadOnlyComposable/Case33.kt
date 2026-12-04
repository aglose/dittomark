// reports read only usage inside fast collection helper lambda

import androidx.compose.ui.util.fastMap

$STRING_RESOURCE

@Composable
fun Example(ids: List<Int>): String = ids.fastMap { stringResource(it) }.joinToString()
