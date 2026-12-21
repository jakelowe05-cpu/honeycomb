package org.honeycomb.app

import android.app.Activity
import android.app.AlertDialog
import android.content.ContentValues
import android.content.Intent
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.provider.MediaStore
import android.provider.OpenableColumns
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.Button
import android.widget.EditText
import android.widget.GridLayout
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import java.io.File
import java.io.FileOutputStream
import java.net.HttpURLConnection
import java.net.URL
import org.json.JSONObject
import org.json.JSONArray
import java.util.concurrent.Executors

class MainActivity : Activity() {
    private val prefs by lazy { getSharedPreferences("honeycomb", MODE_PRIVATE) }
    private lateinit var content: LinearLayout
    private lateinit var status: TextView
    private var selectedFolder: Uri? = null
    private var cameraUri: Uri? = null
    private var bibleApiKey: String = ""
    private val filesRoot by lazy { File(filesDir, "Honeycomb/Files").apply { mkdirs() } }

    private val ink = 0xFF26372D.toInt()
    private val muted = 0xFF647166.toInt()
    private val paper = 0xFFF5F3EC.toInt()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        selectedFolder = prefs.getString("backup_folder", null)?.let(Uri::parse)
        showHome()
    }

    private fun rounded(color: Int, radius: Float = 12f): GradientDrawable =
        GradientDrawable().apply {
            setColor(color)
            cornerRadius = radius * resources.displayMetrics.density
            setStroke((2.5f * resources.displayMetrics.density).toInt(), 0xFF242424.toInt())
        }

    private fun base(title: String, subtitle: String) {
        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(22, 24, 22, 18)
            setBackgroundColor(paper)
        }
        root.addView(TextView(this).apply {
            text = "h o n e y c o m b"; textSize = 14f; setTextColor(0xFF58745D.toInt()); typeface = Typeface.DEFAULT_BOLD
        })
        root.addView(TextView(this).apply {
            text = title; textSize = 28f; setTextColor(ink); typeface = Typeface.DEFAULT_BOLD; setPadding(0, 16, 0, 3)
        })
        root.addView(TextView(this).apply { text = subtitle; textSize = 14f; setTextColor(muted) })
        val scroll = ScrollView(this)
        content = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(0, 18, 0, 12) }
        scroll.addView(content)
        root.addView(scroll, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(root)
    }

    private fun addText(text: String, size: Float = 15f, bold: Boolean = false) {
        content.addView(TextView(this).apply {
            this.text = text; textSize = size; setTextColor(ink)
            if (bold) typeface = Typeface.DEFAULT_BOLD
            setPadding(0, 9, 0, 9)
        })
    }

    private fun addButton(label: String, action: () -> Unit) {
        content.addView(Button(this).apply {
            text = label; isAllCaps = false; setOnClickListener { action() }
        }, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 8 })
    }

    private fun addTile(grid: GridLayout, emoji: String, name: String, description: String, color: Int, action: () -> Unit) {
        val card = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; gravity = Gravity.START; setPadding(17, 17, 15, 17)
            background = rounded(color, 9f); isClickable = true; isFocusable = true
            elevation = 5f * resources.displayMetrics.density
            setOnClickListener {
                animate().scaleX(1.045f).scaleY(1.045f).setDuration(90).withEndAction {
                    animate().scaleX(1f).scaleY(1f).setDuration(110).withEndAction { action() }.start()
                }.start()
            }
        }
        card.addView(TextView(this).apply { text = emoji; textSize = 27f; setPadding(0, 0, 0, 13) })
        card.addView(TextView(this).apply { text = name; textSize = 17f; setTextColor(ink); typeface = Typeface.DEFAULT_BOLD })
        card.addView(TextView(this).apply { text = description; textSize = 12f; setTextColor(0xFF46564A.toInt()); setPadding(0, 5, 0, 0) })
        grid.addView(card, GridLayout.LayoutParams().apply {
            width = 0; height = ViewGroup.LayoutParams.WRAP_CONTENT
            columnSpec = GridLayout.spec(GridLayout.UNDEFINED, 1f); setMargins(0, 0, 10, 12)
        })
    }

    private fun showHome() {
        base("Welcome to your world.", "Your people. Your memories. Your digital home.")
        val intro = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL; setPadding(18, 18, 18, 18); background = rounded(0xFFE4EBDD.toInt(), 24f)
        }
        intro.addView(TextView(this).apply { text = "A space that's yours"; textSize = 19f; setTextColor(ink); typeface = Typeface.DEFAULT_BOLD })
        intro.addView(TextView(this).apply {
            text = "Bring your files, devices, and trusted people together in one place."
            textSize = 13f; setTextColor(muted); setPadding(0, 6, 0, 12)
        })
        intro.addView(Button(this).apply {
            text = if (selectedFolder == null) "Set up my first backup" else "View my backup settings"
            isAllCaps = false; setOnClickListener { showBackup() }
        })
        content.addView(intro, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 18 })
        addText("EXPLORE YOUR HONEYCOMB", 11f, true)
        val grid = GridLayout(this).apply { columnCount = 2; useDefaultMargins = false }
        addTile(grid, "🏡", "My Space", "Your personal apps and tools.", 0xFFFFD447.toInt()) { showMySpace() }
        addTile(grid, "💛", "My People", "Your profile and identity.", 0xFFFF7186.toInt()) { showProfile() }
        addTile(grid, "📁", "My Files", "Create and manage documents.", 0xFF65C8EF.toInt()) { showFiles() }
        addTile(grid, "🛡️", "My Protection", "Keep what matters safe.", 0xFFA9DD65.toInt()) { showBackup() }
        addTile(grid, "🎬", "My Media", "Photos, music, and videos.", 0xFFC99CEB.toInt()) { showMedia() }
        addTile(grid, "✨", "My World", "Tools and possibilities.", 0xFFFFA34D.toInt()) {
            showInfo("My World", "The add-on directory and integrations are still under development.")
        }
        content.addView(grid)
        addText("Your digital life, connected your way.", 12f)
        addText("Android local profile, files, media selection, and camera capture are available. Backup encryption and peer replication are not implemented on Android yet.", 11f)
    }


    private fun showMySpace() {
        base("My Space", "Your personal apps, tools, and projects.")
        val project = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(18, 18, 18, 18)
            background = rounded(0xFFFFD447.toInt(), 9f)
            elevation = 5f * resources.displayMetrics.density
        }
        project.addView(TextView(this).apply {
            text = "✦  THE PROMISE PROJECT"
            textSize = 19f; setTextColor(0xFF242424.toInt()); typeface = Typeface.DEFAULT_BOLD
        })
        project.addView(TextView(this).apply {
            text = "Your Scripture and faith workspace. Bible AI, God's promises, angel encounters, Scripture texts, and research belong together here."
            textSize = 13f; setTextColor(0xFF242424.toInt()); setPadding(0, 7, 0, 12)
        })
        project.addView(Button(this).apply {
            text = "Open The Promise Project"; isAllCaps = false
            setOnClickListener { showBibleAi() }
        })
        content.addView(project, LinearLayout.LayoutParams(-1, -2).apply { bottomMargin = 16 })
        addText("OTHER PERSONAL TOOLS", 11f, true)
        addText("Your personal apps and tools will appear here as they are added.")
        addButton("Back to home") { showHome() }
    }

    private fun showBibleAi() {
        base("The Promise Project", "A place to ask, explore, and understand Scripture.")
        val endpoint = EditText(this).apply { hint = "AI service address"; setText(prefs.getString("bible_endpoint", "https://api.openai.com/v1/chat/completions")) }
        val model = EditText(this).apply { hint = "Model"; setText(prefs.getString("bible_model", "gpt-4o-mini")) }
        val key = EditText(this).apply { hint = "API key (session only)"; inputType = 129; setText(bibleApiKey) }
        val transcript = TextView(this).apply {
            text = "Welcome. Ask anything about the Bible, faith, a passage, or a question you are working through. We will explore it together."
            textSize = 16f; setTextColor(ink); setPadding(14, 14, 14, 14); background = rounded(0xFFFFFDF5.toInt(), 12f)
        }
        content.addView(transcript)
        val question = EditText(this).apply { hint = "What is on your mind?"; minLines = 2; gravity = Gravity.TOP }
        content.addView(question)
        val executor = Executors.newSingleThreadExecutor()
        val main = Handler(Looper.getMainLooper())
        val conversation = mutableListOf<Pair<String, String>>()
        addButton("Send") {
            val q = question.text.toString().trim()
            val apiUrl = prefs.getString("bible_endpoint", "https://api.openai.com/v1/chat/completions") ?: ""
            val modelName = prefs.getString("bible_model", "gpt-4o-mini") ?: ""
            val apiKey = bibleApiKey
            if (q.isBlank()) { toast("Type a message first."); return@addButton }
            transcript.text = transcript.text.toString() + "\n\nYou: " + q + "\n\nThe Promise Project: Thinking…"
            question.setText("")
            executor.execute {
                val answer = runCatching {
                    val connection = URL(apiUrl).openConnection() as HttpURLConnection
                    connection.requestMethod = "POST"; connection.connectTimeout = 15000; connection.readTimeout = 60000; connection.doOutput = true
                    connection.setRequestProperty("Content-Type", "application/json")
                    if (apiKey.isNotBlank()) connection.setRequestProperty("Authorization", "Bearer " + apiKey)
                    try {
                        val messages = JSONArray().put(JSONObject().put("role", "system").put("content", "You are the conversational Scripture guide inside The Promise Project. Be warm, direct, thoughtful, and easy to talk to. Answer the user’s actual question first; do not turn ordinary questions into onboarding, setup instructions, questionnaires, or repeated follow-up questions. Ask for clarification only when truly necessary. Keep answers clear and reasonably concise unless the user asks for depth. Distinguish Scripture from interpretation, give accurate references when known, never invent quotations, and never claim to speak for God."))
                        conversation.takeLast(12).forEach { (role, text) -> messages.put(JSONObject().put("role", role).put("content", text)) }
                        messages.put(JSONObject().put("role", "user").put("content", q))
                        val body = JSONObject().put("model", modelName).put("messages", messages)
                        connection.outputStream.use { it.write(body.toString().toByteArray(Charsets.UTF_8)) }
                        val code = connection.responseCode
                        val stream = if (code in 200..299) connection.inputStream else connection.errorStream
                        val raw = stream.bufferedReader().use { it.readText() }
                        if (code !in 200..299) error("AI service returned HTTP " + code + ".")
                        JSONObject(raw).getJSONArray("choices").getJSONObject(0).getJSONObject("message").getString("content")
                    } finally { connection.disconnect() }
                }.fold({ it }, { "I could not connect to the AI service. Open AI connection to check the service address, model, and key." })
                main.post {
                    conversation.add("user" to q); conversation.add("assistant" to answer)
                    transcript.text = transcript.text.toString().replace("The Promise Project: Thinking…", "The Promise Project: " + answer)
                }
            }
        }
        addButton("AI connection") {
            val panel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(18, 8, 18, 4); addView(endpoint); addView(model); addView(key) }
            AlertDialog.Builder(this).setTitle("AI connection")
                .setMessage("Connect your preferred AI service once. The main screen stays focused on conversation.")
                .setView(panel).setNegativeButton("Cancel", null)
                .setPositiveButton("Save") { _, _ ->
                    prefs.edit().putString("bible_endpoint", endpoint.text.toString().trim()).putString("bible_model", model.text.toString().trim()).apply()
                    bibleApiKey = key.text.toString().trim(); toast("AI connection saved. Your API key stays in this session only.")
                }.show()
        }
        addText("The AI service is not bundled with this preview. Connect an OpenAI-compatible service once using AI connection.")
        addButton("Back to My Space") { showMySpace() }
        addButton("Back to home") { showHome() }
    }
    private fun showProfile() {
        base("My Profile", "Your personal Honeycomb identity on this device.")
        val name = EditText(this).apply { hint = "Display name"; setText(prefs.getString("profile_name", "")) }
        val about = EditText(this).apply { hint = "A little about me"; minLines = 3; setText(prefs.getString("profile_about", "")) }
        val location = EditText(this).apply { hint = "Location (optional)"; setText(prefs.getString("profile_location", "")) }
        content.addView(name); content.addView(about); content.addView(location)
        addButton("Save profile") {
            prefs.edit().putString("profile_name", name.text.toString().trim())
                .putString("profile_about", about.text.toString().trim())
                .putString("profile_location", location.text.toString().trim()).apply()
            toast("Profile saved on this device.")
        }
        addText("This is a local profile, not yet a discoverable public account. Friend connections, posts, groups, and messaging are not implemented.")
        addButton("Back to home") { showHome() }
    }

    private fun showFiles() {
        base("My Files", "Your private Honeycomb documents and imports.")
        addButton("Create text document") { editDocument(null) }
        addButton("Import a file…") {
            startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE); type = "*/*"
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }, 4103)
        }
        val entries = filesRoot.listFiles()?.sortedBy { it.name } ?: emptyList()
        addText("YOUR FILES • ${entries.size}", 11f, true)
        if (entries.isEmpty()) addText("Nothing here yet. Create a document or import a file.")
        entries.forEach { file ->
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            row.addView(TextView(this).apply { text = file.name; setTextColor(ink) }, LinearLayout.LayoutParams(0, -2, 1f))
            val isText = file.extension.equals("txt", true) || file.extension.equals("md", true)
            if (isText) row.addView(Button(this).apply { text = "Edit"; isAllCaps = false; setOnClickListener { editDocument(file) } })
            row.addView(Button(this).apply {
                text = "Rename"; isAllCaps = false
                setOnClickListener { renameFile(file) }
            })
            row.addView(Button(this).apply {
                text = "Delete"; isAllCaps = false
                setOnClickListener { if (file.delete()) showFiles() else toast("Could not delete file.") }
            })
            content.addView(row)
        }
        addButton("Back to home") { showHome() }
    }

    private fun editDocument(existing: File?) {
        val name = EditText(this).apply { hint = "Document name"; setText(existing?.nameWithoutExtension ?: "New document") }
        val body = EditText(this).apply {
            hint = "Start writing…"; minLines = 10; gravity = Gravity.TOP
            if (existing != null) setText(runCatching { existing.readText() }.getOrDefault(""))
        }
        val panel = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL; setPadding(20, 4, 20, 4); addView(name); addView(body) }
        AlertDialog.Builder(this).setTitle(if (existing == null) "New document" else "Edit document")
            .setView(panel).setNegativeButton("Cancel", null).setPositiveButton("Save") { _, _ ->
                val baseName = name.text.toString().trim()
                val cleanName = safeFileName(baseName)
                if (cleanName == null) { toast("Use a file name without path characters."); return@setPositiveButton }
                val target = File(filesRoot, "$cleanName.txt")
                if (existing == null && target.exists()) {
                    toast("A file with that name already exists.")
                    return@setPositiveButton
                }
                if (existing != null && target != existing && target.exists()) {
                    toast("A file with that name already exists.")
                    return@setPositiveButton
                }
                runCatching { writeDocumentSafely(existing, target, body.text.toString()) }
                    .onSuccess { toast("Document saved."); showFiles() }
                    .onFailure { toast("Could not save document: ${it.message}") }
            }.show()
    }

    private fun safeFileName(value: String): String? {
        val name = value.trim()
        if (name.isBlank() || name.length > 100 || name == "." || name == "..") return null
        if (name.any { it.isISOControl() || it in charArrayOf('/', '\\', ':', '*', '?', '"', '<', '>', '|') }) return null
        return name
    }

    private fun writeDocumentSafely(existing: File?, target: File, body: String) {
        require(target.canonicalFile.parentFile == filesRoot.canonicalFile) { "Invalid destination." }
        val temp = File(filesRoot, ".hny-tmp-${System.nanoTime()}")
        val backup = File(filesRoot, ".hny-bak-${System.nanoTime()}")
        try {
            FileOutputStream(temp).use { it.write(body.toByteArray(Charsets.UTF_8)); it.fd.sync() }
            val replacing = target.exists()
            if (replacing && !target.renameTo(backup)) error("Could not stage the previous document.")
            if (!temp.renameTo(target)) {
                if (replacing) backup.renameTo(target)
                error("Could not finalize the saved document.")
            }
            backup.delete()
            if (existing != null && existing != target) existing.delete()
        } finally {
            temp.delete()
            if (backup.exists() && !target.exists()) backup.renameTo(target)
            backup.delete()
        }
    }

    private fun renameFile(file: File) {
        val field = EditText(this).apply { hint = "New file name"; setText(file.name) }
        AlertDialog.Builder(this).setTitle("Rename file").setView(field)
            .setNegativeButton("Cancel", null).setPositiveButton("Rename") { _, _ ->
                val clean = safeFileName(field.text.toString())
                if (clean == null) { toast("Use a valid file name."); return@setPositiveButton }
                val target = File(filesRoot, clean)
                if (target == file) return@setPositiveButton
                if (target.exists()) { toast("A file with that name already exists."); return@setPositiveButton }
                if (file.canonicalFile.parentFile != filesRoot.canonicalFile || !file.renameTo(target)) {
                    toast("Could not rename this file.")
                } else {
                    toast("File renamed.")
                    showFiles()
                }
            }.show()
    }

    private fun showMedia() {
        base("My Media", "Bring photos, music, and videos into your Honeycomb library.")
        addButton("Take a photo") { capturePhoto() }
        addButton("Add media from device…") {
            startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE); type = "image/*"
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }, 4104)
        }
        addButton("Add audio or video…") {
            startActivityForResult(Intent(Intent.ACTION_OPEN_DOCUMENT).apply {
                addCategory(Intent.CATEGORY_OPENABLE)
                type = "*/*"
                putExtra(Intent.EXTRA_MIME_TYPES, arrayOf("audio/*", "video/*"))
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
            }, 4104)
        }
        val media = prefs.getStringSet("media_uris", emptySet())?.toList() ?: emptyList()
        addText("YOUR MEDIA • ${media.size}", 11f, true)
        if (media.isEmpty()) addText("Your library is empty. Take a photo or add media from your device.")
        media.forEach { raw ->
            val uri = Uri.parse(raw)
            val label = displayName(uri) ?: uri.lastPathSegment ?: "Media item"
            val row = LinearLayout(this).apply { orientation = LinearLayout.HORIZONTAL; gravity = Gravity.CENTER_VERTICAL }
            row.addView(TextView(this).apply { text = label; setTextColor(ink) }, LinearLayout.LayoutParams(0, -2, 1f))
            row.addView(Button(this).apply {
                text = "Open"; isAllCaps = false
                setOnClickListener {
                    val type = contentResolver.getType(uri) ?: "*/*"
                    runCatching { startActivity(Intent(Intent.ACTION_VIEW).setDataAndType(uri, type).addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)) }
                        .onFailure { toast("No app available to open this media.") }
                }
            })
            row.addView(Button(this).apply {
                text = "Remove"; isAllCaps = false
                setOnClickListener { removeMedia(raw); showMedia() }
            })
            content.addView(row)
        }
        addText("Honeycomb keeps your selected media references on this device. A built-in media player and encrypted media backup are not implemented yet.")
        addButton("Back to home") { showHome() }
    }

    private fun capturePhoto() {
        val values = ContentValues().apply {
            put(MediaStore.Images.Media.DISPLAY_NAME, "Honeycomb-${System.currentTimeMillis()}.jpg")
            put(MediaStore.Images.Media.MIME_TYPE, "image/jpeg")
            put(MediaStore.Images.Media.RELATIVE_PATH, "Pictures/Honeycomb")
        }
        val uri = contentResolver.insert(MediaStore.Images.Media.EXTERNAL_CONTENT_URI, values)
        if (uri == null) { toast("Could not prepare a photo destination."); return }
        cameraUri = uri
        val intent = Intent(MediaStore.ACTION_IMAGE_CAPTURE).putExtra(MediaStore.EXTRA_OUTPUT, uri)
            .addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
        if (intent.resolveActivity(packageManager) == null) {
            contentResolver.delete(uri, null, null); cameraUri = null; toast("No camera app is available.")
        } else startActivityForResult(intent, 4105)
    }

    private fun showBackup() {
        base("My Protection", "Choose a folder you want Honeycomb to protect.")
        status = TextView(this).apply { textSize = 14f; setTextColor(0xFF334638.toInt()); setPadding(0, 12, 0, 12) }
        content.addView(status)
        addButton("Choose folder on this device") {
            val intent = Intent(Intent.ACTION_OPEN_DOCUMENT_TREE).apply {
                addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION or Intent.FLAG_GRANT_PERSISTABLE_URI_PERMISSION)
            }
            startActivityForResult(intent, 4102)
        }
        addButton("Forget selected folder") { selectedFolder = null; prefs.edit().remove("backup_folder").apply(); updateFolderStatus() }
        addText("Selecting a folder only saves access permission. Android backup encryption, scheduled backup, peer replication, and restore are not implemented yet.")
        addButton("Back to home") { showHome() }
        updateFolderStatus()
    }

    private fun updateFolderStatus() {
        if (!::status.isInitialized) return
        status.text = selectedFolder?.let { "Selected folder:\n$it\n\nFolder access permission is saved on this device." } ?: "No folder selected yet."
    }

    private fun displayName(uri: Uri): String? =
        contentResolver.query(uri, arrayOf(OpenableColumns.DISPLAY_NAME), null, null, null)?.use { cursor ->
            if (cursor.moveToFirst()) cursor.getString(0) else null
        }

    private fun addMedia(uri: Uri) {
        val set = (prefs.getStringSet("media_uris", emptySet()) ?: emptySet()).toMutableSet()
        set.add(uri.toString())
        prefs.edit().putStringSet("media_uris", set).apply()
    }

    private fun removeMedia(raw: String) {
        val set = (prefs.getStringSet("media_uris", emptySet()) ?: emptySet()).toMutableSet()
        set.remove(raw); prefs.edit().putStringSet("media_uris", set).apply()
    }

    private fun toast(message: String) = android.widget.Toast.makeText(this, message, android.widget.Toast.LENGTH_LONG).show()

    @Deprecated("Deprecated API retained for compatibility with the current Android project")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (resultCode == Activity.RESULT_OK) {
            when (requestCode) {
                4102 -> {
                    val uri = data?.data ?: return
                    val flags = data.flags and (Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION)
                    contentResolver.takePersistableUriPermission(uri, flags)
                    selectedFolder = uri; prefs.edit().putString("backup_folder", uri.toString()).apply(); updateFolderStatus()
                }
                4103 -> {
                    val uri = data?.data ?: return
                    runCatching {
                        val name = safeFileName(displayName(uri) ?: "Imported file")
                            ?: throw IllegalArgumentException("The selected file has an invalid name.")
                        val target = File(filesRoot, name)
                        require(target.canonicalFile.parentFile == filesRoot.canonicalFile) { "Invalid import destination." }
                        if (target.exists()) throw IllegalStateException("A file with that name already exists.")
                        contentResolver.openInputStream(uri).use { input ->
                            requireNotNull(input) { "Could not read the selected file." }
                            FileOutputStream(target).use { output -> input.copyTo(output) }
                        }
                    }.onSuccess { toast("File imported into My Files."); showFiles() }
                        .onFailure { toast("Import failed: ${it.message}") }
                }
                4104 -> {
                    val uri = data?.data ?: return
                    runCatching { contentResolver.takePersistableUriPermission(uri, Intent.FLAG_GRANT_READ_URI_PERMISSION) }
                    addMedia(uri); showMedia()
                }
                4105 -> {
                    val uri = cameraUri
                    if (uri != null) { addMedia(uri); toast("Photo captured and added to My Media.") }
                    cameraUri = null; showMedia()
                }
            }
        } else if (requestCode == 4105) {
            cameraUri?.let { contentResolver.delete(it, null, null) }
            cameraUri = null
        }
    }

    private fun showInfo(title: String, message: String) {
        base(title, "A part of your Honeycomb")
        addText(message)
        addButton("Back to home") { showHome() }
    }
}
