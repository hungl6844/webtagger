import init, { get_file, read_from_file, set_file, write_to_file } from './pkg/webtagger.js';

const audioFileInput = document.getElementById('audio-file');
const albumCoverInput = document.getElementById('album-cover');
const titleInput = document.getElementById('title');
const artistInput = document.getElementById('artist');
const albumInput = document.getElementById('album');
const albumArtistInput = document.getElementById('album-artist');
const coverPreview = document.getElementById('cover-preview');
const fieldsTextarea = document.getElementById('fields');
const form = document.getElementById('tag-form');
const clearButton = document.getElementById('clear-button');
const status = document.getElementById('status');
const downloadButton = document.getElementById('download');
let coverObjectUrl = null;
let downloadUrl = null;
let downloadName = '';

function clearCoverPreview() {
    if (coverObjectUrl) {
        URL.revokeObjectURL(coverObjectUrl);
        coverObjectUrl = null;
    }
    coverPreview.removeAttribute('src');
    coverPreview.style.display = 'none';
}

function showCoverFile(file) {
    clearCoverPreview();
    if (!file || !file.type.startsWith('image/')) {
        return;
    }
    coverObjectUrl = URL.createObjectURL(file);
    coverPreview.src = coverObjectUrl;
    coverPreview.style.display = 'block';
}

function showCoverData(mimeType, base64Data) {
    clearCoverPreview();
    if (!mimeType || !base64Data) {
        return;
    }
    coverPreview.src = `data:${mimeType};base64,${base64Data}`;
    coverPreview.style.display = 'block';
}

function clearDownload() {
    if (downloadUrl) {
        URL.revokeObjectURL(downloadUrl);
        downloadUrl = null;
    }
    downloadName = '';
    downloadButton.classList.remove('visible');
    downloadButton.hidden = true;
}

function downloadUpdatedFile() {
    if (!downloadUrl) {
        return;
    }
    const link = document.createElement('a');
    link.href = downloadUrl;
    link.download = downloadName;
    link.click();
}

albumCoverInput.addEventListener('change', function (event) {
    showCoverFile(event.target.files[0]);
});

function setStatus(message, kind = '') {
    status.textContent = message;
    status.className = 'status';
    if (kind) {
        status.classList.add(kind);
    }
}

async function fileToBytes(file) {
    const buffer = await file.arrayBuffer();
    return new Uint8Array(buffer);
}

function buildFieldsJson() {
    const fields = {};

    if (titleInput.value.trim()) {
        fields.title = titleInput.value.trim();
    }
    if (artistInput.value.trim()) {
        fields.artist = artistInput.value.trim();
    }
    const album = {};
    if (albumInput.value.trim()) {
        album.album = albumInput.value.trim();
    }
    if (albumArtistInput.value.trim()) {
        album.album_artist = albumArtistInput.value.trim();
    }
    if (Object.keys(album).length > 0) {
        fields.album = album;
    }

    return fields;
}

async function refreshFieldsPreview() {
    const fields = buildFieldsJson();
    fieldsTextarea.value = JSON.stringify(fields, null, 2);
    return fields;
}

function applyFieldsJson(json) {
    const fields = JSON.parse(json);
    titleInput.value = fields.title || '';
    artistInput.value = fields.artist || '';
    albumInput.value = fields.album?.album || '';
    showCoverData(fields.album?.cover?.mime_type, fields.album?.cover?.data);
    albumArtistInput.value = fields.album?.album_artist || '';
    fieldsTextarea.value = JSON.stringify(fields, null, 2);
}

async function loadAudioFile() {
    const audioFile = audioFileInput.files && audioFileInput.files[0];
    if (!audioFile) {
        return;
    }

    setStatus('Reading tags...', '');
    try {
        set_file(await fileToBytes(audioFile));
        applyFieldsJson(await read_from_file(audioFile.name));
        setStatus('Tags loaded.');
    } catch (error) {
        const message = error && typeof error === 'object' && 'message' in error
            ? String(error.message)
            : String(error);
        setStatus(message || 'Unable to read tags.', 'error');
        console.error('read_from_file failed', error);
    }
}

async function handleSubmit(event) {
    event.preventDefault();

    const audioFile = audioFileInput.files && audioFileInput.files[0];
    if (!audioFile) {
        setStatus('Choose an audio file first.', 'error');
        return;
    }

    setStatus('Reading files and calling Rust...', '');
    clearDownload();

    try {
        set_file(await fileToBytes(audioFile));
        const fields = await refreshFieldsPreview();
        await write_to_file(
            audioFile.name,
            JSON.stringify(fields),
            albumCoverInput.files && albumCoverInput.files[0] ?
                await fileToBytes(albumCoverInput.files[0]) : null,
            albumCoverInput.files && albumCoverInput.files[0] ?
                albumCoverInput.files[0].type || 'application/octet-stream' : null
        );
        const updatedBytes = get_file();

        const output = new Blob([updatedBytes], { type: audioFile.type || 'application/octet-stream' });
        downloadUrl = URL.createObjectURL(output);
        downloadName = `updated-${audioFile.name}`;
        downloadButton.classList.add('visible');
        downloadButton.hidden = false;
        setStatus(`Rust returned ${updatedBytes.length} bytes. Download is ready.`, 'ok');
    } catch (error) {
        const message = error && typeof error === 'object' && 'message' in error
            ? String(error.message)
            : String(error);
        setStatus(message || 'Unknown error', 'error');
        console.error('write_to_file failed', error);
    }
}

function resetForm() {
    form.reset();
    clearCoverPreview();
    fieldsTextarea.value = '{}';
    clearDownload();
    setStatus('Waiting for a file.');
}

async function run() {
    await init();
    fieldsTextarea.value = '{}';
    setStatus('WASM loaded');

    form.addEventListener('submit', handleSubmit);
    clearButton.addEventListener('click', resetForm);
    downloadButton.addEventListener('click', downloadUpdatedFile);

    audioFileInput.addEventListener('change', () => {
        void loadAudioFile();
    });

    [titleInput, artistInput, albumInput, albumArtistInput, albumCoverInput].forEach((element) => {
        element.addEventListener('input', () => {
            void refreshFieldsPreview();
        });
        element.addEventListener('change', () => {
            void refreshFieldsPreview();
        });
    });

    void refreshFieldsPreview();
}

void run();
