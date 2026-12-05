package org.honeycomb.app

import android.app.Activity
import android.content.Intent
import android.net.Uri
import android.os.Bundle
import android.provider.DocumentsContract
import android.view.Gravity
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import android.graphics.Typeface

class MainActivity : Activity() {
    private val prefs by lazy { getSharedPreferences("honeycomb", MODE_PRIVATE) }
    private lateinit var content: LinearLayout
    private lateinit var status: TextView
    private var selectedFolder: Uri? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        selectedFolder = prefs.getString("backup_folder", null)?.let(Uri::parse)
        showHome()
    }

    private fun base(title: String, subtitle: String) {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(22, 26, 22, 24)
            setBackgroundColor(0xFFF5F4EF.toInt())
        }
        root.addView(TextView(this).apply {
            text = "H O N E Y C O M B"
            textSize = 13f
            setTextColor(0xFF58745D.toInt())
            typeface = Typeface.DEFAULT_BOLD
        })
        root.addView(TextView(this).apply {
            text = title
            textSize = 29f
            setTextColor(0xFF202820.toInt())
            typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 18, 0, 4)
        })
        root.addView(TextView(this).apply {
            text = subtitle
            textSize = 15f
            setTextColor(0xFF59645A.toInt())
        })
        val scroll = ScrollView(this)
        content = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(0, 18, 0, 10)
        }
        scroll.addView(content)
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        val nav = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
        }
        listOf("Home", "Backup", "Connections", "Network").forEach { label ->
            nav.addView(Button(this).apply {
                text = label
                textSize = 11f
                setOnClickListener { when (label) {
                    "Home" -> showHome()
                    "Backup" -> showBackup()
                    "Connections" -> showInfo("Connections", "Your personal community space will live here. Posts, groups, and messaging are not implemented in this preview.")
                    else -> showInfo("My Network", "Trusted-device pairing and encrypted peer storage are not connected to this Android preview yet.")
                } }
            }, LinearLayout.LayoutParams(0, -2, 1f))
        }
        root.addView(nav)
        setContentView(root)
    }

    private fun addText(text: String, size: Float = 15f, bold: Boolean = false) {
        content.addView(TextView(this).apply {
            this.text = text
            textSize = size
            setTextColor(0xFF263329.toInt())
            if (bold) typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 9, 0, 9)
        })
    }

    private fun addButton(label: String, action: () -> Unit) {
        content.addView(Button(this).apply {
            text = label
            isAllCaps = false
            setOnClickListener { action() }
        }, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 8 })
    }

    private fun tile(name: String, description: String, action: () -> Unit) {
        addButton("$name  ›") { action() }
        addText(description, 13f)
    }

    private fun showHome() {
        base("Your ecosphere", "Your data. Your devices. Your people.")
        tile("Backup", "Choose a folder on this phone to include in your Honeycomb plan.") { showBackup() }
        tile("Media", "Your personal media library — coming next.") { showInfo("Media", "A local media library and player are planned. No media is uploaded or shared by this preview.") }
        tile("Connections", "Your own community space — coming next.") { showInfo("Connections", "Community posts, groups, and private conversations are planned. This screen is not connected to a social network yet.") }
        tile("My Network", "Trusted people and devices — coming next.") { showInfo("My Network", "Peer pairing and encrypted replication are not implemented in this Android preview.") }
        tile("Files", "Your local files and imports — coming next.") { showInfo("Files", "A unified Honeycomb file browser is planned.") }
        tile("Applications & Settings", "Integrations, privacy, and preferences — coming next.") { showInfo("Settings", "Application integrations and detailed privacy controls are planned.") }
        addText("ANDROID PREVIEW • Local folder selection only. No cloud account or central server.", 12f)
    }

    private fun showBackup() {
        base("Backup", "Select a folder you want Honeycomb to protect.")
        status = TextView(this).apply {
            textSize = 14f
            setTextColor(0xFF334638.toInt())
            setPadding(0, 12, 0, 12)
        }
        content.addView(status)
        addButton("Choose folder on this device") {
            val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE)
            intent.addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
            startActivityForResult(intent, 4102)
        }
        addButton("Forget selected folder") {
            selectedFolder = null
            prefs.edit().remove("backup_folder").apply()
            updateFolderStatus()
        }
        addText("Important: selecting a folder does not create a backup yet. Encryption, scheduled backup, peer replication, and restore are not implemented in this Android build.", 13f)
        updateFolderStatus()
    }

    private fun updateFolderStatus() {
        if (!::status.isInitialized) return
        status.text = selectedFolder?.let { "Selected folder:\n$it\n\nFolder access permission is saved on this device." }
            ?: "No folder selected yet."
    }

    @Deprecated("Deprecated in Android API; retained for broad device compatibility")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode == 4102 && resultCode == Activity.RESULT_OK) {
            val uri = data?.data ?: return
            val flags = data.flags and (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
            contentResolver.takePersistableUriPermission(uri, flags)
            selectedFolder = uri
            prefs.edit().putString("backup_folder", uri.toString()).apply()
            updateFolderStatus()
        }
    }

    private fun showInfo(title: String, message: String) {
        base(title, "Honeycomb Android preview")
        addText(message)
        addButton("Back to home") { showHome() }
    }
}
