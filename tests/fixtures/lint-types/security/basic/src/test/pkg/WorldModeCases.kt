package test.pkg

import java.io.File

fun modes(f: File) {
    f.setReadable(true, false)
    f.setWritable(true, false)
    f.setReadable(true, true)
    f.setReadable(false, false)
    f.setWritable(false, false)
}
