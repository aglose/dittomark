package c24

import androidx.compose.runtime.Composable
import androidx.compose.runtime.compositionLocalOf

enum class Month {
    January,
}

@Composable
fun Month.shortName(): String = LocalMonthName.current

val LocalMonthName = compositionLocalOf { "Jan" }

@Composable
fun Example(): Map<Month, String> = Month.entries.associateWith { month ->
    month.shortName()
}
