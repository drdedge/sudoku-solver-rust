// What happens to a photo on the device before it is sent to be read: it is made smaller
// and encoded again as a JPEG, which drops the camera's location and other metadata. The
// picture is otherwise sent as taken; 1,280 pixels is the size of the largest photos the
// reader was measured on (bench/README.md).

export async function prepare(file: Blob, max = 1280): Promise<Blob> {
  const bitmap = await createImageBitmap(file);
  const k = Math.min(1, max / Math.max(bitmap.width, bitmap.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(bitmap.width * k);
  canvas.height = Math.round(bitmap.height * k);
  canvas.getContext('2d')!.drawImage(bitmap, 0, 0, canvas.width, canvas.height);
  bitmap.close();
  const blob = await new Promise<Blob | null>((resolve) => canvas.toBlob(resolve, 'image/jpeg', 0.92));
  if (!blob) throw new Error('could not encode the photo');
  return blob;
}
