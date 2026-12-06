package test.pkg

class Releaser(private val acquirer: Acquirer) {
    fun stop() {
        acquirer.lock?.release()
    }
}
