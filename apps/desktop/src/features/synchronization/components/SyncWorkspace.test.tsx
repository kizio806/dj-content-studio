import { fireEvent, render, screen, waitFor } from '@testing-library/react';
import { describe, expect, it, vi } from 'vitest';
import type { ProjectDto } from '../../../lib/desktop-ipc';
import { formatOffsetLabel, SyncWorkspace } from './SyncWorkspace';

const syncProject: ProjectDto = {
  id: '11111111-1111-4111-8111-111111111111',
  name: 'Sync Test',
  folderId: null,
  status: 'media_imported',
  createdAt: '2026-12-11T10:00:00.000Z',
  updatedAt: '2026-12-11T10:00:00.000Z',
  cameraVideo: {
    originalFilename: 'cam.mp4',
    storedRelativePath: 'source/camera.mp4',
    mimeType: 'video/mp4',
    fileSizeBytes: 1000,
    importedAt: '2026-12-11T10:00:00.000Z',
    metadata: {
      durationSeconds: 30,
      width: 1920,
      height: 1080,
      fps: 30,
      codec: 'h264',
      pixelFormat: 'yuv420p',
      hasAudio: true,
      fileSizeBytes: 1000,
    },
  },
  masterAudio: {
    originalFilename: 'master.wav',
    storedRelativePath: 'source/master.wav',
    mimeType: 'audio/wav',
    fileSizeBytes: 2000,
    importedAt: '2026-12-11T10:00:00.000Z',
    metadata: {
      durationSeconds: 32,
      sampleRate: 48000,
      channels: 2,
      codec: 'pcm_s16le',
      bitRate: 1536000,
      fileSizeBytes: 2000,
    },
  },
  tracks: [],
  sync: { offsetMs: 120, mode: 'manual', confidence: null, updatedAt: '2026-12-11T10:00:00.000Z' },
  templateId: 'transition',
  themeId: 'default',
  brandLabelOverride: null,
  latestRender: null,
};

describe('SyncWorkspace', () => {
  it('handles playback play/pause, timeline seeking, numeric & coarse offset adjustment, nudge, reset, and save', async () => {
    expect(formatOffsetLabel(0)).toBe('0 ms (0.00s)');
    expect(formatOffsetLabel(250)).toBe('+250 ms (0.25s)');
    expect(formatOffsetLabel(-500)).toBe('-500 ms (-0.50s)');

    const onSaveOffset = vi.fn().mockResolvedValue(true);
    const onDirtyChange = vi.fn();
    const { container, rerender } = render(
      <SyncWorkspace
        project={syncProject}
        onSaveOffset={onSaveOffset}
        onDirtyChange={onDirtyChange}
      />,
    );

    const video = container.querySelector('video')!;
    const audio = container.querySelector('audio')!;
    expect(video.muted).toBe(true);

    let videoTime = 0;
    let audioTime = 0;
    Object.defineProperty(video, 'currentTime', {
      get: () => videoTime,
      set: (v: number) => {
        videoTime = v;
      },
      configurable: true,
    });
    Object.defineProperty(audio, 'currentTime', {
      get: () => audioTime,
      set: (v: number) => {
        audioTime = v;
      },
      configurable: true,
    });
    Object.defineProperty(video, 'paused', { value: true, writable: true, configurable: true });
    Object.defineProperty(audio, 'paused', { value: true, writable: true, configurable: true });
    video.play = vi.fn().mockImplementation(async () => {
      Object.defineProperty(video, 'paused', { value: false, writable: true, configurable: true });
    });
    video.pause = vi.fn().mockImplementation(() => {
      Object.defineProperty(video, 'paused', { value: true, writable: true, configurable: true });
    });
    audio.play = vi.fn().mockImplementation(async () => {
      Object.defineProperty(audio, 'paused', { value: false, writable: true, configurable: true });
    });
    audio.pause = vi.fn().mockImplementation(() => {
      Object.defineProperty(audio, 'paused', { value: true, writable: true, configurable: true });
    });

    // Seek back to 0 while offset is +500ms so desiredAudioTime (-0.5s) < 0: audio stays paused at 0
    fireEvent.change(screen.getByLabelText(/Coarse adjustment/), { target: { value: '500' } });
    fireEvent.change(screen.getByLabelText(/Timeline:/), { target: { value: '0' } });
    expect(audio.currentTime).toBe(0);
    fireEvent.click(screen.getByRole('button', { name: 'Play Sync Preview' }));
    await waitFor(() => {
      expect(video.play).toHaveBeenCalledTimes(1);
    });
    expect(audio.play).not.toHaveBeenCalled();

    // Advance video while offset +500ms still yields negative desiredAudioTime (0.25 - 0.5 = -0.25)
    video.currentTime = 0.25;
    audio.currentTime = 1.25;
    fireEvent.timeUpdate(video);
    expect(audio.currentTime).toBe(0);
    expect(audio.pause).toHaveBeenCalled();

    // Advance video past offset (2.0 - 0.5 = 1.5s): starts audio playback synced to 1.5s
    video.currentTime = 2.0;
    fireEvent.timeUpdate(video);
    expect(audio.currentTime).toBeCloseTo(1.5, 4);
    expect(audio.play).toHaveBeenCalledTimes(1);

    // Drift within <= 0.04s tolerance does NOT re-seek audio
    audio.currentTime = 1.52;
    fireEvent.timeUpdate(video);
    expect(audio.currentTime).toBeCloseTo(1.52, 4);

    // Drift beyond > 0.04s tolerance DOES re-seek audio
    audio.currentTime = 1.6;
    fireEvent.timeUpdate(video);
    expect(audio.currentTime).toBeCloseTo(1.5, 4);

    fireEvent.click(screen.getByRole('button', { name: 'Pause' }));
    expect(video.pause).toHaveBeenCalled();
    expect(audio.pause).toHaveBeenCalled();

    // Seek forward so desiredAudioTime >= 0 (5.0 - 0.5 = 4.5s) starts playback cleanly
    vi.mocked(audio.play).mockClear();
    fireEvent.change(screen.getByLabelText(/Timeline:/), { target: { value: '5' } });
    expect(video.currentTime).toBe(5);
    expect(audio.currentTime).toBeCloseTo(4.5, 4);
    fireEvent.click(screen.getByRole('button', { name: 'Play Sync Preview' }));
    await waitFor(() => {
      expect(audio.play).toHaveBeenCalled();
      expect(audio.currentTime).toBeCloseTo(4.5, 4);
    });
    expect(screen.getByRole('button', { name: 'Pause' })).toBeInTheDocument();

    Object.defineProperty(video, 'paused', { value: true, writable: true, configurable: true });
    Object.defineProperty(audio, 'paused', { value: true, writable: true, configurable: true });
    fireEvent.ended(video);
    expect(screen.getByRole('button', { name: 'Play Sync Preview' })).toBeInTheDocument();
    expect(audio.pause).toHaveBeenCalled();

    // Toggle back to playing then switch projects to verify resetKey resets playback cleanly
    fireEvent.click(screen.getByRole('button', { name: 'Play Sync Preview' }));
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Pause' })).toBeInTheDocument();
    });
    fireEvent.click(screen.getByRole('button', { name: 'Pause' }));

    // Toggle camera mute checkbox & test ended event
    fireEvent.click(screen.getByLabelText('Mute camera scratch audio'));
    expect(video.muted).toBe(false);
    fireEvent.ended(video);

    // Direct numeric input + clamping + fine nudges
    const numInput = screen.getByLabelText(/Exact Offset/);
    fireEvent.change(numInput, { target: { value: '450' } });
    expect(screen.getAllByText('+450 ms (0.45s)').length).toBeGreaterThan(0);

    fireEvent.click(screen.getByRole('button', { name: '-100ms' }));
    fireEvent.click(screen.getByRole('button', { name: '-10ms' }));
    fireEvent.click(screen.getByRole('button', { name: '+10ms' }));
    fireEvent.click(screen.getByRole('button', { name: '+100ms' }));
    expect(screen.getAllByText('+450 ms (0.45s)').length).toBeGreaterThan(0);

    fireEvent.change(numInput, { target: { value: '-250' } });
    expect(screen.getAllByText('-250 ms (-0.25s)').length).toBeGreaterThan(0);

    fireEvent.click(screen.getByRole('button', { name: 'Save Sync Offset' }));
    await waitFor(() => {
      expect(onSaveOffset).toHaveBeenCalledWith(syncProject.id, -250);
      expect(screen.getByText('Offset saved')).toBeInTheDocument();
    });

    // Save error branch does not display 'Offset saved'
    onSaveOffset.mockRejectedValueOnce(new Error('Invalid offset'));
    fireEvent.click(screen.getByRole('button', { name: 'Save Sync Offset' }));
    await waitFor(() => {
      expect(screen.queryByText('Offset saved')).not.toBeInTheDocument();
    });

    fireEvent.click(screen.getByRole('button', { name: 'Reset 0ms' }));
    expect(screen.getAllByText('0 ms (0.00s)').length).toBeGreaterThan(0);

    // Playback failure displays accessible error banner with codec hint on NotSupportedError
    const unsupportedErr = new Error('The media could not be loaded');
    unsupportedErr.name = 'NotSupportedError';
    video.play = vi.fn().mockRejectedValueOnce(unsupportedErr);
    fireEvent.click(screen.getByRole('button', { name: 'Play Sync Preview' }));
    await expect(
      screen.findByText(/Unable to play preview media streams.*H\.264\/AAC/i),
    ).resolves.toBeInTheDocument();

    // Project switch resets playback cleanly & unready state shows guidance
    rerender(
      <SyncWorkspace
        project={{ ...syncProject, id: '2222', cameraVideo: null, masterAudio: null }}
        onSaveOffset={onSaveOffset}
      />,
    );
    expect(screen.getByText(/Import both a Camera Recording/i)).toBeInTheDocument();
  });

  it('guards null media refs in useAudioVideoSync before element attachment', async () => {
    const { useAudioVideoSync } = await import('../hooks/useAudioVideoSync');
    let latest!: ReturnType<typeof useAudioVideoSync>;
    function Probe() {
      latest = useAudioVideoSync(0, true, 'p1');
      return <div />;
    }
    render(<Probe />);
    await latest.togglePlay();
    latest.handleSeek(3);
    latest.handleVideoTimeUpdate();
    expect(latest.isPlaying).toBe(false);
    expect(latest.currentTime).toBe(0);
  });

  it('ignores AbortError on background audio sync and surfaces unexpected playback rejections', async () => {
    const onSaveOffset = vi.fn().mockResolvedValue(true);
    const { container, rerender } = render(
      <SyncWorkspace project={syncProject} onSaveOffset={onSaveOffset} />,
    );
    const video = container.querySelector('video')!;
    const audio = container.querySelector('audio')!;

    Object.defineProperty(video, 'duration', { value: 20, configurable: true });
    Object.defineProperty(audio, 'duration', { value: 20, configurable: true });
    Object.defineProperty(video, 'currentTime', { value: 2, writable: true, configurable: true });
    let videoPaused = true;
    Object.defineProperty(video, 'paused', { get: () => videoPaused, configurable: true });
    Object.defineProperty(audio, 'paused', { get: () => true, configurable: true });

    video.play = vi.fn().mockImplementation(async () => {
      videoPaused = false;
    });
    video.pause = vi.fn().mockImplementation(() => {
      videoPaused = true;
    });
    audio.pause = vi.fn();

    // Start playing
    audio.play = vi.fn().mockResolvedValue(undefined);
    fireEvent.click(screen.getByRole('button', { name: 'Play Sync Preview' }));
    await waitFor(() => {
      expect(screen.getByRole('button', { name: 'Pause' })).toBeInTheDocument();
    });

    // AbortError during offset change sync is ignored
    const abortErr = new DOMException('Aborted', 'AbortError');
    audio.play = vi.fn().mockRejectedValueOnce(abortErr);
    rerender(
      <SyncWorkspace
        project={{ ...syncProject, sync: { ...syncProject.sync, offsetMs: 100 } }}
        onSaveOffset={onSaveOffset}
      />,
    );
    await waitFor(() => {
      expect(audio.play).toHaveBeenCalled();
    });
    expect(screen.queryByText(/Unable to play preview media streams/i)).not.toBeInTheDocument();

    // Unexpected rejection surfaces error banner
    audio.play = vi.fn().mockRejectedValueOnce(new Error('Device lost'));
    rerender(
      <SyncWorkspace
        project={{ ...syncProject, sync: { ...syncProject.sync, offsetMs: 200 } }}
        onSaveOffset={onSaveOffset}
      />,
    );
    await expect(
      screen.findByText(/Unable to play preview media streams/i),
    ).resolves.toBeInTheDocument();
  });
});
