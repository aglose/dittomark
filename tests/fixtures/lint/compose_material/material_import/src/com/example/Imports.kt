package com.example

import androidx.compose.material.Button
import androidx.compose.material.*
import androidx.compose.material.Text as M2Text
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.Add
import androidx.compose.material.ripple.rememberRipple
import androidx.compose.material.pullrefresh.pullRefresh
import androidx.compose.material.ExperimentalMaterialApi
import androidx.compose.material.ExperimentalMaterialApiX
import androidx.compose.material.iconsfoo.X
import androidx.compose.material3.Text
import androidx.compose.material3.*
import androidx.compose.materialfoo.Bar
import foo.androidx.compose.material.Baz
import foo.androidx.compose.material
import androidx.compose.material.`Surface`
import androidx.compose.runtime.Composable

@Composable
fun Sample() {
    // A fully qualified use is not an import, and is not reported.
    androidx.compose.material.Divider()
    Text("a")
}
