package com.example.crash

import androidx.navigation.navDeepLink

val before2 = navDeepLink { }
val paren = navDeepLink(({ }))
val after2 = navDeepLink { }
