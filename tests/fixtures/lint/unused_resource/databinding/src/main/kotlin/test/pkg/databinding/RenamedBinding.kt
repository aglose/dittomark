package test.pkg.databinding

import androidx.databinding.ViewDataBinding

class RenamedBinding : ViewDataBinding()

fun renamed(): ViewDataBinding = RenamedBinding()
