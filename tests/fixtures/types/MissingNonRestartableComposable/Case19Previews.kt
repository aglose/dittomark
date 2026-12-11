package case19.previews

import androidx.compose.ui.tooling.preview.Preview

@Preview(name = "light")
@Preview(name = "dark")
annotation class LightDark

@LightDark
annotation class Nested

@Cycle
annotation class Cycle
