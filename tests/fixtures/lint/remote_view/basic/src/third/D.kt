package third

fun d(pkg: String) {
    RemoteViews(pkg, test.pkg.R.layout.bad)
    RemoteViews(pkg, test.pkg.R.layout.bad) { }
}
