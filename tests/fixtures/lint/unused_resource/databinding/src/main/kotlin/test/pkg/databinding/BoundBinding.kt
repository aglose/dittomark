package test.pkg.databinding

import androidx.databinding.ViewDataBinding

class BoundBinding : ViewDataBinding() {
    companion object {
        fun inflate(): BoundBinding = BoundBinding()
    }
}
