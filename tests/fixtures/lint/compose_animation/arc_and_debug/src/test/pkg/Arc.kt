package test.pkg

import androidx.compose.animation.core.ArcAnimationSpec
import androidx.compose.animation.core.ArcMode
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.geometry.Size

val a = ArcAnimationSpec<Offset>()
val b = ArcAnimationSpec<Float>()
val c = ArcAnimationSpec<IntOffset>(ArcMode.ArcBelow)
val d = ArcAnimationSpec<DpOffset>()
val e = ArcAnimationSpec<Color>()
val f = ArcAnimationSpec<Size?>()
val g: ArcAnimationSpec<Float> = ArcAnimationSpec()
val h = androidx.compose.animation.core.ArcAnimationSpec<Int>()
val i = ArcAnimationSpec<androidx.compose.ui.geometry.Offset>()
val j = ArcAnimationSpec<Offset?>()
val k = ArcAnimationSpec<Double>(durationMillis = 100)
fun <T> generic() = ArcAnimationSpec<T>()
val l = ArcAnimationSpec<List<Int>>()
