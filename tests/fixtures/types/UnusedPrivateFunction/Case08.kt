package c8

override fun funA() {
    objectA.resolve(valA, object : MyCallback {
        override fun onResolveFailed(throwable: Throwable) {
            errorMessage.visibility = View.VISIBLE
        }
    })
}
