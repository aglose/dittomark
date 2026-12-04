package com.example.sub

import androidx.compose.runtime.Composable
import com.example.sub.Unit

class Unit

// `Unit` is this file's own import here, not kotlin.Unit.
@Composable
fun UpperOtherUnit(): Unit = Unit()

@Composable
fun lowerOtherUnit(): Unit = Unit()
