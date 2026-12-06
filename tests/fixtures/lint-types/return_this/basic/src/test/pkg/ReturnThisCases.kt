package test.pkg

import androidx.annotation.ReturnThis

class Builder {
    @ReturnThis
    fun ok(): Builder {
        return this
    }

    @ReturnThis
    fun okExpr(): Builder = this

    @ReturnThis
    fun bad(): Builder {
        return Builder()
    }

    @ReturnThis
    fun badExpr(): Builder = Builder()
}
