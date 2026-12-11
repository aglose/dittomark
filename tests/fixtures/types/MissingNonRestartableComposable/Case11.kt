package case11

import androidx.compose.runtime.Composable
import androidx.compose.runtime.ExplicitGroupsComposable
import androidx.compose.runtime.NonRestartableComposable
import androidx.compose.runtime.NonSkippableComposable
import androidx.compose.runtime.ReadOnlyComposable

@Composable
fun Content() {}

@Composable
@NonRestartableComposable
fun AlreadyNonRestartable() = Content()

@Composable
@NonSkippableComposable
fun ExplicitlyNonSkippable() = Content()

@Composable
@ExplicitGroupsComposable
fun ExplicitGroups() = Content()

@Composable
@ReadOnlyComposable
fun ReadOnlyContent() {}

@Composable
fun ReadOnlyWrapper() = ReadOnlyContent()

@Composable
@NonRestartableComposable
fun NonRestartableChild() = Content()

@Composable
fun NonRestartableChildWrapper() = NonRestartableChild()

@Composable
@NonSkippableComposable
fun NonSkippableChild() = Content()

@Composable
fun NonSkippableChildWrapper() = NonSkippableChild()

@Composable
@ExplicitGroupsComposable
fun ExplicitGroupsChild() = Content()

@Composable
fun ExplicitGroupsChildWrapper() = ExplicitGroupsChild()
