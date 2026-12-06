package test.pkg

import java.io.BufferedReader
import java.io.BufferedWriter
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.FileDescriptor
import java.io.FileReader
import java.io.FileWriter
import java.io.InputStream
import java.io.InputStreamReader
import java.io.OutputStream
import java.io.OutputStreamWriter
import java.io.PrintWriter
import java.io.Writer
import java.nio.channels.ReadableByteChannel
import java.nio.charset.StandardCharsets
import java.nio.file.Path
import java.util.Scanner

fun testEncoding(
    s: String,
    bytes: ByteArray,
    file: File,
    fd: FileDescriptor,
    input: InputStream,
    output: OutputStream,
    writer: Writer,
    channel: ReadableByteChannel,
    path: Path,
    baos: ByteArrayOutputStream,
) {
    // String.getBytes
    (s as java.lang.String).getBytes()
    ("hello" as java.lang.String).getBytes()
    ("h\u00e9llo" as java.lang.String).getBytes()
    (s as java.lang.String).getBytes(Charsets.UTF_8)
    (s as java.lang.String).getBytes("UTF-8")

    // String constructor
    java.lang.String(bytes)
    java.lang.String(bytes, 0, 5)
    java.lang.String(bytes, Charsets.UTF_8)
    java.lang.String(bytes, "UTF-8")
    String(bytes)

    // FileReader / FileWriter
    FileReader(file)
    FileReader("path.txt")
    FileReader(fd)
    FileReader(file, Charsets.UTF_8)
    FileWriter(file)
    FileWriter(file, true)
    FileWriter("path.txt")
    FileWriter(fd)
    FileWriter(file, StandardCharsets.UTF_8)
    BufferedReader(FileReader(file))
    BufferedWriter(FileWriter(file))

    // InputStreamReader / OutputStreamWriter
    InputStreamReader(input)
    BufferedReader(InputStreamReader(input))
    InputStreamReader(input, Charsets.UTF_8)
    InputStreamReader(input, "UTF-8")
    OutputStreamWriter(output)
    BufferedWriter(OutputStreamWriter(output))
    OutputStreamWriter(output, Charsets.UTF_8)

    // PrintWriter
    PrintWriter(file)
    PrintWriter("path.txt")
    PrintWriter(output)
    PrintWriter(writer)
    PrintWriter(file, "UTF-8")
    PrintWriter(file, Charsets.UTF_8)

    // Scanner
    Scanner(file)
    Scanner(input)
    Scanner(channel)
    Scanner(path)
    Scanner("literal source")
    Scanner(file, "UTF-8")
    Scanner(input, Charsets.UTF_8)

    // ByteArrayOutputStream.toString
    baos.toString()
    baos.toString("UTF-8")
}
