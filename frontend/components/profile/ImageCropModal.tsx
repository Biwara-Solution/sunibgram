'use client';

import { useState } from 'react';
import Cropper, { type Area } from 'react-easy-crop';
import { Modal } from '@/components/ui/Modal';
import { compressImage, IMAGE_MAX_BYTES } from '@/lib/compressImage';
import { getCroppedFile } from '@/lib/cropImage';
import { offWhile } from '@/lib/offWhile';

interface ImageCropModalProps {
  imageSrc: string;
  filename: string;
  aspect: number;
  maxSizeBytes?: number;
  onComplete: (file: File, preview: string) => void;
  onClose: () => void;
}

export function ImageCropModal({ imageSrc, filename, aspect, maxSizeBytes = IMAGE_MAX_BYTES.avatar, onComplete, onClose }: ImageCropModalProps) {
  const [crop, setCrop] = useState({ x: 0, y: 0 });
  const [zoom, setZoom] = useState(1);
  const [area, setArea] = useState<Area>();
  const [busy, setBusy] = useState(false);
  const [problem, setProblem] = useState('');

  const use = async () => {
    if (!area) return;
    setBusy(true);
    try {
      const file = await compressImage(await getCroppedFile(imageSrc, area, filename), { maxDimension: 1200, maxSizeBytes });
      if (file.size > maxSizeBytes) setProblem('This photo is too big. Choose another one.');
      else onComplete(file, URL.createObjectURL(file));
    } catch {
      setProblem("Couldn't open this photo. Choose another one.");
    } finally {
      setBusy(false);
    }
  };

  return (
    <Modal
      title="Crop photo"
      closeLabel="Cancel"
      width={480}
      onClose={onClose}
      footer={
        <button type="button" className="button is-solid" style={{ width: '100%' }} {...offWhile(!area || busy)} onClick={() => void use()}>
          Use photo
        </button>
      }
    >
      <div className="crop-area">
        <Cropper
          image={imageSrc}
          crop={crop}
          zoom={zoom}
          aspect={aspect}
          cropShape={aspect === 1 ? 'round' : 'rect'}
          showGrid={false}
          onCropChange={setCrop}
          onZoomChange={setZoom}
          onCropComplete={(_, pixels) => setArea(pixels)}
          mediaProps={{ onError: () => setProblem("Couldn't open this photo. Choose another one.") }}
        />
      </div>
      <label className="crop-zoom">
        Zoom
        <input type="range" min={1} max={3} step={0.01} value={zoom} onChange={(e) => setZoom(Number(e.target.value))} />
      </label>
      {problem && (
        <p role="alert" className="error-text" style={{ padding: '0 20px 16px' }}>
          {problem}
        </p>
      )}
    </Modal>
  );
}
