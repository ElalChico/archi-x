#!/usr/bin/env python3
"""
AI Classifier para Organizador de Escritorio
ULTRA-LIGERO - Solo 2 MB + 4 modelos ONNX
Compatible con CPU Atom y Linux
"""

import os
import sys
import json
import argparse
from pathlib import Path

# Verificar dependencias mínimas
try:
    import numpy as np
except ImportError:
    print("Instalar: pip install numpy")
    sys.exit(1)

try:
    import onnxruntime as ort
except ImportError:
    print("Instalar: pip install onnxruntime")
    sys.exit(1)

try:
    from PIL import Image
except ImportError:
    print("Instalar: pip install pillow")
    sys.exit(1)

# Clases de clasificación
IMAGE_CLASSES = {
    0: "foto_personal",
    1: "screenshot", 
    2: "logo_icono",
    3: " documento",  # PDF/imagen escaneada
    4: "paisaje",
    5: "producto",
    6: "video_cuadro",  # Frames de video
    7: "dibujo",
}

class AIFileClassifier:
    def __init__(self, models_dir=None):
        """Inicializar con modelos ONNX ultra-ligeros"""
        if models_dir is None:
            models_dir = Path(__file__).parent / "models"
        
        self.models_dir = Path(models_dir)
        self.sessions = {}
        self._load_models()
    
    def _load_models(self):
        """Cargar modelos ONNX - Solo carga los necesarios"""
        try:
            # MobileNet cuantizado - 3.8 MB
            model_path = self.models_dir / "mobilenetv2_quantized.onnx"
            if model_path.exists():
                self.sessions['image'] = ort.InferenceSession(
                    str(model_path),
                    providers=['CPUExecutionProvider']
                )
        except Exception as e:
            print(f"Advertencia: No se pudo cargar modelo de imágenes: {e}")
    
    def preprocess_image(self, image_path, target_size=(224, 224)):
        """Preprocesar imagen para el modelo"""
        try:
            img = Image.open(image_path).convert('RGB')
            img = img.resize(target_size, Image.Resampling.BILINEAR)
            
            # Normalizar como MobileNet espera
            img_array = np.array(img, dtype=np.float32)
            img_array = (img_array - 127.5) / 127.5  # Normalización [-1, 1]
            img_array = np.transpose(img_array, (2, 0, 1))  # Cambiar a CHW
            img_array = np.expand_dims(img_array, 0)  # Añadir batch
            
            return img_array
        except Exception as e:
            return None
    
    def classify_image(self, image_path):
        """Clasificar una imagen - devuelve tema y confianza"""
        if 'image' not in self.sessions:
            return None, 0.0
        
        preprocessed = self.preprocess_image(image_path)
        if preprocessed is None:
            return None, 0.0
        
        try:
            # Inferencia
            inputs = self.sessions['image'].get_inputs()[0]
            outputs = self.sessions['image'].run(None, {inputs.name: preprocessed})
            
            # Obtener clase con mayor confianza
            probs = outputs[0][0]
            class_id = int(np.argmax(probs))
            confidence = float(np.max(probs))
            
            return IMAGE_CLASSES.get(class_id, "otros"), confidence
        except Exception as e:
            return None, 0.0
    
    def analyze_image_properties(self, image_path):
        """Análisis rápido de propiedades de imagen (0 dependencias externas)"""
        try:
            img = Image.open(image_path)
            w, h = img.size
            
            # Propiedades simples pero útiles
            properties = {
                "width": w,
                "height": h,
                "format": img.format,
                "mode": img.mode,
                "is_large": w > 1000 or h > 1000,
                "is_small": w < 500 and h < 500,
                "aspect_ratio": w / h if h > 0 else 1.0,
            }
            
            # Inferir tipo por dimensiones
            if properties["is_large"]:
                properties["suggested_theme"] = "FotosPersonales"
            elif w < 800 and h < 600:
                properties["suggested_theme"] = "CapturasPantalla"
            else:
                properties["suggested_theme"] = "OtrasImagenes"
            
            img.close()
            return properties
        except Exception as e:
            return {}
    
    def classify_file(self, file_path):
        """Clasificar cualquier archivo - devuelve JSON con resultados"""
        path = Path(file_path)
        result = {
            "path": str(file_path),
            "detected_type": "unknown",
            "confidence": 0.0,
            "suggested_theme": "SinClasificar",
            "properties": {},
        }
        
        # Por archivo no imagen, usar análisis rápido
        if path.suffix.lower() not in ['.jpg', '.jpeg', '.png', '.webp', '.gif', '.bmp', '.tiff']:
            # Clasificación por nombre
            name_lower = path.name.lower()
            
            if 'screenshot' in name_lower or 'captura' in name_lower:
                result["detected_type"] = "screenshot"
                result["suggested_theme"] = "CapturasPantalla"
            elif 'logo' in name_lower or 'icon' in name_lower:
                result["detected_type"] = "logo"
                result["suggested_theme"] = "IconosLogos"
            elif 'cv' in name_lower or 'curriculum' in name_lower:
                result["detected_type"] = "cv"
                result["suggested_theme"] = "CV"
            else:
                result["detected_type"] = "document"
                result["suggested_theme"] = "OtrosDocumentos"
            
            return result
        
        # Archivos de imagen
        properties = self.analyze_image_properties(file_path)
        result["properties"] = properties
        
        # Usar IA si está disponible
        ai_theme, confidence = self.classify_image(file_path)
        if ai_theme:
            result["detected_type"] = ai_theme
            result["confidence"] = confidence
            result["suggested_theme"] = self._map_theme(ai_theme)
        else:
            # Usar propiedades como fallback
            if properties.get("suggested_theme"):
                result["suggested_theme"] = properties["suggested_theme"]
        
        return result
    
    def _map_theme(self, detected_theme):
        """Mapear temas detectados a MediaTheme de tu app"""
        theme_map = {
            "foto_personal": "FotosPersonales",
            "screenshot": "CapturasPantalla",
            "logo_icono": "IconosLogos",
            "documento": "OtrosDocumentos",
            "paisaje": "OtrasImagenes",
            "producto": "Otros",
            "video_cuadro": "CapturasVideo",
            "dibujo": "Diagramas",
        }
        return theme_map.get(detected_theme, "SinClasificar")

def main():
    parser = argparse.ArgumentParser(description="AI File Classifier para Organizador")
    parser.add_argument("path", help="Ruta del archivo o carpeta")
    parser.add_argument("--json", action="store_true", help="Salida JSON")
    parser.add_argument("--models-dir", help="Directorio de modelos")
    
    args = parser.parse_args()
    
    classifier = AIFileClassifier(args.models_dir)
    
    path = Path(args.path)
    results = []
    
    if path.is_file():
        results = [classifier.classify_file(path)]
    elif path.is_dir():
        # Procesar solo archivos, ignorar carpetas
        for file_path in path.rglob('*'):
            if file_path.is_file():
                results.append(classifier.classify_file(file_path))
    
    if args.json:
        print(json.dumps(results, indent=2))
    else:
        for r in results:
            print(f"{r['path']}: {r['suggested_theme']} (conf: {r['confidence']:.2f})")

if __name__ == "__main__":
    main()