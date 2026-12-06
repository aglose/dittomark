package test.pkg

import android.annotation.SuppressLint
import android.os.Build
import java.io.IOException
import java.nio.channels.AsynchronousFileChannel
import java.nio.channels.FileChannel
import java.nio.file.FileSystem
import java.nio.file.Files
import java.nio.file.NoSuchFileException
import java.nio.file.Path
import java.nio.file.StandardCopyOption
import java.nio.file.StandardCopyOption.ATOMIC_MOVE
import java.nio.file.StandardOpenOption
import java.nio.file.attribute.FileAttribute
import java.nio.file.attribute.PosixFilePermissions
import java.nio.file.attribute.UserPrincipalLookupService
import java.nio.file.spi.FileSystemProvider

class NioCases {
    fun testAll(
        path: Path,
        fs: FileSystem,
        fsp: FileSystemProvider,
        upls: UserPrincipalLookupService,
        attr: FileAttribute<*>,
    ) {
        AsynchronousFileChannel.open(path)
        fs.newWatchService()
        fs.getUserPrincipalLookupService()
        upls.lookupPrincipalByName("root")
        PosixFilePermissions.fromString("rwxr-xr-x")
        Files.getPosixFilePermissions(path)
        Files.setPosixFilePermissions(path, emptySet())
        fsp.createLink(path, path)
        fsp.createSymbolicLink(path, path)
        Files.copy(path, path, StandardCopyOption.ATOMIC_MOVE, StandardCopyOption.COPY_ATTRIBUTES)
        Files.copy(path, path, ATOMIC_MOVE)
        Files.copy(path, path, StandardCopyOption.REPLACE_EXISTING)
        FileChannel.open(path, StandardOpenOption.SPARSE, StandardOpenOption.DELETE_ON_CLOSE)
        FileChannel.open(path, StandardOpenOption.READ)
        Files.createFile(path, attr)
        try {
            Files.readAllBytes(path)
        } catch (e: NoSuchFileException) {
        }
        try {
            Files.readAllBytes(path)
        } catch (e: NoSuchFileException) {
        } catch (e: IOException) {
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            AsynchronousFileChannel.open(path)
            fs.newWatchService()
        }
    }

    @SuppressLint("NioDesugaring")
    fun suppressed(path: Path, fs: FileSystem) {
        AsynchronousFileChannel.open(path)
        fs.newWatchService()
    }
}
