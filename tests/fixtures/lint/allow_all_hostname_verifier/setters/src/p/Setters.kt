package p

import org.apache.http.conn.ssl.SSLSocketFactory
import org.apache.http.conn.ssl.SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER
import javax.net.ssl.HostnameVerifier
import javax.net.ssl.HttpsURLConnection
import java.net.URL

class Setters(private val stored: HttpsURLConnection) {
    fun reported(conn: HttpsURLConnection, url: URL, nullable: HttpsURLConnection?) {
        conn.setHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        conn.hostnameVerifier = SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER
        conn.setHostnameVerifier(ALLOW_ALL_HOSTNAME_VERIFIER)
        HttpsURLConnection.setDefaultHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        javax.net.ssl.HttpsURLConnection.setDefaultHostnameVerifier(org.apache.http.conn.ssl.SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        (url.openConnection() as HttpsURLConnection).setHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        nullable?.setHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        nullable?.hostnameVerifier = SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER
        stored.setHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
    }

    fun notReported(conn: HttpsURLConnection, sf: SSLSocketFactory, v: HostnameVerifier) {
        sf.setHostnameVerifier(SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER)
        sf.hostnameVerifier = SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER
        conn.setHostnameVerifier(v)
        conn.setHostnameVerifier(SSLSocketFactory.STRICT_HOSTNAME_VERIFIER)
        conn.hostnameVerifier = SSLSocketFactory.BROWSER_COMPATIBLE_HOSTNAME_VERIFIER
        conn.setHostnameVerifier((SSLSocketFactory.ALLOW_ALL_HOSTNAME_VERIFIER))
        conn.setSSLSocketFactory(null)
        HttpsURLConnection.setDefaultHostnameVerifier(v)
    }
}
