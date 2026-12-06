package com.example

import android.annotation.SuppressLint
import androidx.compose.material.Colors
import androidx.compose.material.darkColors
import androidx.compose.material.lightColors
import androidx.compose.material.lightColors as makeLightColors
import androidx.compose.ui.graphics.Color

fun PositiveNamedArgs() {
    lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
    darkColors(
        primary = Color.Blue,
        surface = Color.Blue,
        onPrimary = Color.White,
        onSurface = Color.Black,
    )
    Colors(
        primary = Color.Red,
        primaryVariant = Color.Green,
        secondary = Color.Yellow,
        secondaryVariant = Color.Cyan,
        background = Color.Red,
        surface = Color.Gray,
        error = Color.Red,
        onPrimary = Color.White,
        onSecondary = Color.Black,
        onBackground = Color.Black,
        onSurface = Color.Black,
        onError = Color.White,
        isLight = true,
    )
}

fun PositivePositionalArgs() {
    lightColors(
        Color.Red,       // primary
        Color.Blue,      // primaryVariant
        Color.Red,       // secondary
        Color.Green,     // secondaryVariant
        Color.Cyan,      // background
        Color.Gray,      // surface
        Color.Magenta,   // error
        Color.White,     // onPrimary
        Color.Black,     // onSecondary
        Color.Black,     // onBackground
        Color.Black,     // onSurface
        Color.White,     // onError
    )
}

fun PositiveVariablesAndIndirection(paramColor: Color) {
    val a = Color.Red
    val b = a
    val on1 = Color.White
    val on2 = Color.Black
    lightColors(
        primary = b,
        background = Color.Red,
        onPrimary = on1,
        onBackground = on2,
    )

    var reassigned = Color.Red
    reassigned = Color.Blue
    lightColors(
        primary = reassigned,
        surface = Color.Blue,
        onPrimary = Color.White,
        onSurface = Color.Black,
    )
    lightColors(
        primary = reassigned,
        surface = Color.Red,
        onPrimary = Color.White,
        onSurface = Color.Black,
    )

    lightColors(
        primary = TopLevelRed,
        background = Color.Red,
        onPrimary = TopLevelWhite,
        onBackground = Color.Black,
    )

    lightColors(
        primary = Palette.Primary,
        background = Color(0xFF112233),
        onPrimary = Palette.OnPrimary,
        onBackground = Palette.OnBg,
    )

    lightColors(
        primary = paramColor,
        background = paramColor,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
}

fun MissingOnColorAndDefaults() {
    // primary and background are both Color.Red; onPrimary is given, onBackground is omitted (default).
    lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
    )
    // primary = Color.White matches default background/surface in source, but library is compiled.
    lightColors(
        primary = Color.White,
        onPrimary = Color.Red,
    )
}

fun VariantsAndSameOnColor() {
    // primary and primaryVariant share onPrimary -> single distinct on-color -> OK
    lightColors(
        primary = Color.Red,
        primaryVariant = Color.Red,
        onPrimary = Color.White,
    )
    // secondary and secondaryVariant share onSecondary -> OK
    lightColors(
        secondary = Color.Blue,
        secondaryVariant = Color.Blue,
        onSecondary = Color.Black,
    )
    // primary and background have same background AND same on-color -> OK
    lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.White,
    )
    // primaryVariant conflicts with secondaryVariant (different on-colors) -> ERROR
    lightColors(
        primaryVariant = Color.Red,
        secondaryVariant = Color.Red,
        onPrimary = Color.White,
        onSecondary = Color.Black,
    )
}

fun NegativeCases() {
    val c = lightColors()
    c.copy(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
    CustomMaterial.lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
}

object CustomMaterial {
    fun lightColors(
        primary: Color,
        background: Color,
        onPrimary: Color,
        onBackground: Color,
    ) {}
}

class ThemeColors {
    companion object {
        val Primary = Color.Red
    }
}

fun AdversarialColors(cond: Boolean) {
    var c = Color.Red
    if (cond) {
        c = Color.Blue
    }
    lightColors(primary = c, background = Color.Red, onPrimary = Color.White, onBackground = Color.Black)
    lightColors(primary = c, background = Color.Blue, onPrimary = Color.White, onBackground = Color.Black)

    var loopC = Color.Red
    for (i in 0..1) {
        loopC = Color.Blue
    }
    lightColors(primary = loopC, background = Color.Red, onPrimary = Color.White, onBackground = Color.Black)

    lightColors(primary = ThemeColors.Primary, background = Color.Red, onPrimary = Color.White, onBackground = Color.Black)
    makeLightColors(primary = Color.Red, background = Color.Red, onPrimary = Color.White, onBackground = Color.Black)
    androidx.compose.material.lightColors(
        primary = Color(0xFFFF0000),
        background = Color(0xFFFF0000),
        onPrimary = Color(0xFFFFFFFF),
        onBackground = Color(0xFF000000),
    )
    lightColors(primary = (Color.Red), background = Color.Red, onPrimary = Color.White, onBackground = Color.Black)
}

@Suppress("ConflictingOnColor")
fun SuppressedKotlin() {
    lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
}

@SuppressLint("ConflictingOnColor")
fun SuppressedLint() {
    lightColors(
        primary = Color.Red,
        background = Color.Red,
        onPrimary = Color.White,
        onBackground = Color.Black,
    )
}
