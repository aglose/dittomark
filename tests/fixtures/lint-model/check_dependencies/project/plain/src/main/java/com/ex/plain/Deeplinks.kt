package com.ex.plain

import android.net.Uri

fun parse(s: String): Uri = Uri.parse(s)   // no androidx.core on this module's classpath
