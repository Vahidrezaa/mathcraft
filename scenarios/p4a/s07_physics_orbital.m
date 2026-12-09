%% s07 — Physics: 3D hydrogen orbital probability clouds + nodal surfaces
% A physics student visualizes |psi|^2 for hydrogen orbitals as
% isosurface-style volume slices (slice plots) and a rotated 3D scatter.
clear; close all; clc;

n = 2; l = 1; m = 0;      % 2p_z orbital
[X, Y, Z] = meshgrid(-8:0.4:8);
r = sqrt(X.^2 + Y.^2 + Z.^2) + 1e-9;
% psi_210 = (1/(4*sqrt(2*pi))) * r * e^(-r/2) * cos(theta)
psi = Z .* exp(-r/2);
P = psi.^2;
P = P / max(P(:));

fprintf('max |psi|^2 (normalized) = %.3f\n', max(P(:)));

% Slice planes through the volume
figure('Name','Orbital slices');
slice(X, Y, Z, P, [], 0, []);      % y = 0 slice
hold on;
slice(X, Y, Z, P, 0, [], []);      % x = 0 slice
colormap(parula); colorbar;
xlabel('x [a0]'); ylabel('y [a0]'); zlabel('z [a0]');
title('|psi_{2p_z}|^2 — two orthogonal slices');
axis equal tight;

% 3D scatter of probability density points (rejection-ish: threshold)
idx = find(P > 0.30);
[xx, yy, zz] = ind2sub(size(P), idx);
figure('Name','Density cloud');
plot3(X(xx), Y(yy), Z(zz), '.', 'MarkerSize', 3);
xlabel('x [a0]'); ylabel('y [a0]'); zlabel('z [a0]');
title('Point cloud of high-probability region');
grid on;
axis equal;

% Nodal plane count sanity via cross-section contour
% (cross-section via contour of the y=0 plane matrix)
figure('Name','xz cross-section');
Pcut = squeeze(P(:, 1, :));
contour(squeeze(X(:,1,1)), squeeze(Z(1,1,:)), Pcut, 12);
xlabel('x'); ylabel('z');
title('P(x,z) at y = 0 — nodal plane visible');
colorbar;

fprintf('done — 3 figures expected\n');
