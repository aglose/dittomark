package c13

import androidx.compose.runtime.Composable
import androidx.compose.runtime.DoubleState
import androidx.compose.runtime.FloatState
import androidx.compose.runtime.IntState
import androidx.compose.runtime.LongState

@Composable
fun IntExample(state: IntState): Int = state.intValue

@Composable
fun LongExample(state: LongState): Long = state.longValue

@Composable
fun FloatExample(state: FloatState): Float = state.floatValue

@Composable
fun DoubleExample(state: DoubleState): Double = state.doubleValue
