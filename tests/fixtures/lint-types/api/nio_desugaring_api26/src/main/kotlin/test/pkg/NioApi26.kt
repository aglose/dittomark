package test.pkg

import java.nio.channels.AsynchronousFileChannel
import java.nio.file.FileSystem
import java.nio.file.Files
import java.nio.file.NoSuchFileException
import java.nio.file.Path

class NioApi26 {
    fun okOnApi26(path: Path, fs: FileSystem) {
        AsynchronousFileChannel.open(path)
        fs.newWatchService()
        try {
            Files.readAllBytes(path)
        } catch (e: NoSuchFileException) {
        }
    }
}
