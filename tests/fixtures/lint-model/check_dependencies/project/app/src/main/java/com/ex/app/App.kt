package com.ex.app

import android.net.Uri
import android.view.View
import androidx.annotation.RequiresApi

fun appCode(view: View) {
    view.setTransitionAlpha(1f)   // API 29
}

@RequiresApi(28)
fun appCode28(view: View) {
    view.setTransitionAlpha(1f)   // API 29, inside @RequiresApi(28)
}

fun parse(s: String): Uri = Uri.parse(s)   // core-ktx is a dependency here
