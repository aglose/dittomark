package test.pkg

import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileReader

fun testAndroidDefaultEncoding(file: File, baos: ByteArrayOutputStream) {
    FileReader(file)
    baos.toString()
}
