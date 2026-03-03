use eframe::egui;
use rodio::{Decoder, OutputStream, Sink};
use std::fs::File;
use std::io::{Cursor, Read};
use std::sync::{Arc, Mutex};

fn main() -> eframe::Result<()> {
    let native_options = eframe::NativeOptions::default();
    eframe::run_native(
        "Open Player 2026",
        native_options,
        Box::new(|_cc| Box::new(MusicApp::new())),
    )
}

struct MusicApp {
    // Usamos Arc y Mutex porque el audio corre en un hilo separado
    sink: Arc<Mutex<Option<Sink>>>,
    _stream: Option<OutputStream>, // Debe mantenerse vivo para que suene
}

impl MusicApp {
    fn new() -> Self {
        // Inicializamos el flujo de audio del Mac
        let (stream, stream_handle) = OutputStream::try_default().unwrap();
        let sink = Sink::try_new(&stream_handle).unwrap();
        
        Self {
            sink: Arc::new(Mutex::new(Some(sink))),
            _stream: Some(stream),
        }
    }
}

impl eframe::App for MusicApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            ui.heading("🚀 Mi Reproductor Rust en Cursor");
            ui.add_space(20.0);

            if ui.button("▶ Reproducir musica.mp3").clicked() {
                if let Ok(sink_lock) = self.sink.lock() {
                    if let Some(sink) = &*sink_lock {
                        // Archivo convertido a MP3 real
                        match File::open("musica_real.mp3") {
                            Ok(mut file) => {
                                // Cargar archivo en memoria para evitar problemas de seeking
                                let mut data = Vec::new();
                                if let Err(e) = file.read_to_end(&mut data) {
                                    eprintln!("Error al leer archivo: {:?}", e);
                                    return;
                                }
                                match Decoder::new(Cursor::new(data)) {
                                    Ok(source) => {
                                        sink.append(source);
                                        sink.play();
                                    }
                                    Err(e) => eprintln!("Error al decodificar audio: {:?}", e),
                                }
                            }
                            Err(e) => eprintln!("No encontré el archivo: {:?}", e),
                        }
                    }
                }
            }

            if ui.button("⏸ Pausar").clicked() {
                if let Ok(sink_lock) = self.sink.lock() {
                    if let Some(sink) = &*sink_lock {
                        sink.pause();
                    }
                }
            }
        });
    }
}