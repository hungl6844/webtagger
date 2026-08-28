import init, { write_to_file } from './pkg/webtagger.js';

const audioFileInput = document.getElementById('audio-file');
const albumCoverInput = document.getElementById('album-cover');
const titleInput = document.getElementById('title');
const artistInput = document.getElementById('artist');
const albumInput = document.getElementById('album');
const fieldsTextarea = document.getElementById('fields');
const form = document.getElementById('tag-form');
const clearButton = document.getElementById('clear-button');
const status = document.getElementById('status');
const downloadLink = document.getElementById('download');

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
    if (albumInput.value.trim()) {
        fields.album = albumInput.value.trim();
    }

    return fields;
}

async function refreshFieldsPreview() {
    const fields = buildFieldsJson();
    fieldsTextarea.value = JSON.stringify(fields, null, 2);
    return fields;
}

async function handleSubmit(event) {
    event.preventDefault();

    const audioFile = audioFileInput.files && audioFileInput.files[0];
    if (!audioFile) {
        setStatus('Choose an audio file first.', 'error');
        return;
    }

    setStatus('Reading files and calling Rust...', '');
    downloadLink.classList.remove('visible');

    try {
        const audioBytes = await fileToBytes(audioFile);
        const fields = await refreshFieldsPreview();
        const updatedBytes = await write_to_file(
            audioFile.name,
            audioBytes,
            JSON.stringify(fields),
            albumCoverInput.files && albumCoverInput.files[0] ?
                await fileToBytes(albumCoverInput.files[0]) : null,
            albumCoverInput.files && albumCoverInput.files[0] ?
                albumCoverInput.files[0].type || 'application/octet-stream' : null
        );

        const output = new Blob([updatedBytes], { type: audioFile.type || 'application/octet-stream' });
        const url = URL.createObjectURL(output);

        downloadLink.href = url;
        downloadLink.download = `updated-${audioFile.name}`;
        downloadLink.classList.add('visible');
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
    fieldsTextarea.value = '{}';
    downloadLink.classList.remove('visible');
    downloadLink.removeAttribute('href');
    setStatus('Waiting for a file.');
}

async function run() {
    await init();
    fieldsTextarea.value = '{}';
    setStatus('WASM loaded. Select a file and fill in the metadata.');

    form.addEventListener('submit', handleSubmit);
    clearButton.addEventListener('click', resetForm);

    [titleInput, artistInput, albumInput, albumCoverInput].forEach((element) => {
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
