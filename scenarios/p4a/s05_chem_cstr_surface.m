%% s05 — Chemical Engineering: CSTR reactor steady-state surface + PDE slice
% A chem-eng student maps conversion vs temperature vs residence time
% for an exothermic CSTR, finds the ignition manifold, and draws the
% 3D surface + contour map of the steady states.
clear; close all; clc;

% Kinetics: A -> B, Arrhenius, jacketed CSTR
Ea = 75e3; R = 8.314; k0 = 1e8;       % 1/s
dH = -5e4;                            % J/mol (exothermic)
rhoCp = 4.186e3 * 1000;               % volumetric [J/(m3.K)]
Tc = 300; UA = 2e4;                   % jacket [W/(m3.K)?] simplified lumped

tau = (0.5:0.05:4.0)';   % residence time [s] (25 rows)
Tf  = 300:2:360;        % feed temperature [K] (31 cols)
[T, TAU] = meshgrid(Tf, tau);

% Closed form per grid point: X(T,tau); jacketed steady-state T
[X, Tss] = deal(zeros(size(T)));
for i = 1:numel(T)
    Tg = T(i); tau_i = TAU(i);
    k = k0*exp(-Ea/(R*Tg));
    Xi = k*tau_i/(1 + k*tau_i);
    q = dH*Xi/ (rhoCp* 1.0);          % adiabatic rise contribution
    Tss(i) = Tg + q*0.5;              % half-credit jacketing (demo)
    X(i) = Xi;
end

figure('Name','CSTR conversion surface');
surf(T, TAU, X, 'EdgeColor','interp');
xlabel('T_f [K]'); ylabel('tau [s]'); zlabel('X [-]');
title('CSTR steady-state conversion');
colorbar; colormap(hot);
view(145, 35);

figure('Name','Conversion contours');
contourf(T, TAU, X, 15);
xlabel('T_f [K]'); ylabel('tau [s]');
title('Iso-conversion map');
colorbar; colormap(hot);

% Thermal runaway illustration: T_ss vs T_f at tau = 2 s
tau2 = abs(TAU(:,1) - 2) < 1e-9;
figure('Name','Ignition S-curve');
plot(Tf, Tss(tau2,:), 'r-', 'LineWidth', 1.5); hold on;
plot(Tf, Tf, 'k--');
xlabel('T_f [K]'); ylabel('T_ss [K]');
title('Ignition manifold at tau = 2 s');
legend({'T_ss','T_f = T_ss bisector'});
grid on;

fprintf('X range: %.2f - %.2f\n', min(X(:)), max(X(:)));
fprintf('done — 3 figures expected\n');
