package case19

import androidx.compose.runtime.Composable
import androidx.compose.ui.tooling.preview.Preview as Shown
import case19.previews.Cycle
import case19.previews.LightDark
import case19.previews.Nested

@Composable
fun Content() {}

@Shown
@Composable
fun AliasedPreview() = Content()

@LightDark
@Composable
fun MultiPreview() = Content()

@Nested
@Composable
fun NestedMultiPreview() = Content()

@Cycle
@Composable
fun CyclePreview() = Content()

@androidx.compose.ui.tooling.preview.Preview
@Composable
fun QualifiedPreview() = Content()
