package app.pkg

import android.net.SSLCertificateSocketFactory
import android.net.SSLCertificateSocketFactory.getInsecure
import java.net.Inet4Address
import java.net.InetAddress
import java.net.Socket
import javax.net.ssl.SSLSocketFactory

class S(private val factory: SSLCertificateSocketFactory, private val plain: SSLSocketFactory) {
    fun f(addr: InetAddress, v4: Inet4Address, host: String, sock: Socket, any: Any) {
        SSLCertificateSocketFactory.getInsecure(0, null)
        android.net.SSLCertificateSocketFactory.getInsecure(0, null)
        getInsecure(0, null)
        val x = SSLCertificateSocketFactory.getInsecure(
            0, null)
        SSLCertificateSocketFactory.getDefault(0)
        factory.createSocket(addr, 443)
        factory.createSocket(v4, 443)
        factory.createSocket(host, 443)
        factory.createSocket(addr, 443, addr, 1)
        factory.createSocket(sock, host, 443, true)
        factory.createSocket()
        factory.createSocket(InetAddress.getByName(host), 443)
        factory.createSocket(any as InetAddress, 443)
        plain.createSocket(addr, 443)
        (any as SSLCertificateSocketFactory).createSocket(addr, 1)
        val local: InetAddress = addr
        factory?.createSocket(local, 2)
    }
}

class Sub : SSLCertificateSocketFactory(0) {
    fun g(addr: InetAddress) {
        createSocket(addr, 1)
        getInsecure(0, null)
    }
}
