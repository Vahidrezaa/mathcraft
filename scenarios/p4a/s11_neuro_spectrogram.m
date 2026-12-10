%% s11 — Neuroscience / Signal Processing: 3D spectrogram + EEG topography
% A neuroscience student studies sleep EEG: continuous wavelet scalogram
% as a 3D surface + time-frequency ridges, and a head topography map.
clear; close all; clc;

fs = 200;                 % sampling rate
t  = 0:1/fs:8;            % 8 s record
% Mixed sleep EEG: alpha spindle burst + delta wave + EMG noise
alpha = 0.8*(sin(2*pi*11*t) .* rect(t, 2.0, 3.8));
delta = 0.6* sin(2*pi*1.5*t);
emg   = 0.25*randn(size(t));
x = alpha + delta + emg;

% STFT spectrogram (segment 100 samples, 50% overlap)
w = hann(100);
[S, f, tt] = specgram_custom(x, w, 50, fs);

figure('Name','Scalogram 3D');
surf(tt, f, 10*log10(S + 1e-6), 'EdgeColor','none');
xlabel('time [s]'); ylabel('frequency [Hz]'); zlabel('power [dB]');
title('EEG spectrogram — spindle burst visible');
colormap(jet); colorbar;
view(135, 40);

% Alpha-band ridge (11 Hz ± 1.5 Hz)
ia = find(f > 9.5 & f < 12.5);
ridge = max(S(ia, :), [], 1);
figure('Name','Alpha ridge');
plot3(tt, 11*ones(size(tt)), ridge, 'LineWidth', 1.6);
xlabel('time [s]'); ylabel('freq [Hz]'); zlabel('power');
title('Alpha-band power ridge');
grid on; box on;

% Head topography: 19 electrode ring layout (10-20 system, simplified)
% Interpolate alpha power onto head disk
elec_ang = (0:360/19:360-1e-9)' * pi/180 - pi/2;   % closed ring: 19 points
nelec = numel(elec_ang);
r = 0.72;
ex = r*cos(elec_ang); ey = r*sin(elec_ang);
pw = 0.5 + 0.5*sin(3*elec_ang) .* (1 - 0.3*rand(19,1));   % occipital-ish max
[HX, HY] = meshgrid(-1:0.04:1);
PW = griddata(ex, ey, pw, HX, HY, 'linear');
figure('Name','Topography');
contourf(HX, HY, PW, 20);
hold on;
plot(ex, ey, 'k.', 'MarkerSize', 8);
theta = linspace(0, 2*pi, 100);
plot(cos(theta), sin(theta), 'k-', 'LineWidth', 2);   % head outline
axis equal; axis off;
title('Alpha power topography (10-20 ring)');
colorbar; colormap(jet);

fprintf('spindle peak power = %.2f\n', max(ridge));
fprintf('done — 3 figures expected\n');

function y = rect(t, a, b)
    y = (t >= a) & (t <= b);
end

function [S, f, tt] = specgram_custom(x, w, hop, fs)
    nseg = length(w);
    n = length(x);
    nframes = floor((n - nseg)/hop) + 1;
    S = zeros(nseg/2, nframes);
    for j = 1:nframes
        seg = x((j-1)*hop + 1 : (j-1)*hop + nseg) .* w;
        Fd = fft(seg);
        S(:, j) = abs(Fd(1:nseg/2)).^2;
    end
    f  = (0:nseg/2-1) * fs / nseg;
    tt = (0:nframes-1) * hop / fs;
end
