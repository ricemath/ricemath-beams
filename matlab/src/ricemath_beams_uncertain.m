function [r, err] = ricemath_beams_uncertain(name, varargin)
    % RICEMATH_BEAMS_UNCERTAIN  Independent scalar measured inputs via the C ABI.
    %   Copyright (c) 2026 Kevin J. Rice
    values = [];
    deviations = [];
    use_single = false;
    kind = 0;
    if any(strcmp(name, {'reactions', 'at', 'extremes'}))
        [kind, constructor] = beam_parts(varargin{1});
        varargin = [constructor, varargin(2:end)];
    end
    for k = 1:numel(varargin)
        [value, deviation] = measured_parts(varargin{k});
        use_single = use_single || isa(value, 'single') || isa(deviation, 'single');
        values(end + 1) = double(value);
        deviations(end + 1) = double(deviation);
    end
    [r, err] = ricemath_beams_mex('__uncertain', name, double(kind), ...
                                  values, deviations, double(use_single));
    if isempty(err)
        % Decode the C notes, preserving corner and input limit warnings.
        if use_single
            values = double(single(values));
            deviations = double(single(deviations));
        end
        [names, seam] = warning_names(name, kind, values, deviations);
        for note = r.notes
            if mod(note, 256) == 1
                index = min(max(1, floor(note / 256)), numel(names));
                input = names{index};
                if ~isempty(seam)
                    input = seam;
                end
                warning('ricemath:beams:near_limit', 'near_limit: %s', input);
            end
        end
        if ~isempty(seam)
            for field = fieldnames(r.unavailable).'
                r.unavailable.(field{1}) = ['jump near ' seam];
            end
        end
        r = rmfield(r, 'notes');
    end
end

function [value, deviation] = measured_parts(x)
    % Validate one independent scalar measured input.
    if isstruct(x)
        if ~isscalar(x) || ~isfield(x, 'value') || ~isfield(x, 'std_dev')
            error('ricemath:beams:argument', 'expected scalar struct with value and std_dev');
        end
        value = x.value;
        deviation = x.std_dev;
    else
        value = x;
        deviation = 0;
    end
    if ~isnumeric(value) || ~isreal(value) || ~isscalar(value)
        error('ricemath:beams:argument', 'value must be a real scalar number');
    end
    if ~isnumeric(deviation) || ~isreal(deviation) || ~isscalar(deviation) || ...
            ~isfinite(deviation) || deviation < 0
        error('ricemath:beams:argument', 'std_dev must be finite and nonnegative');
    end
end

function [kind, constructor] = beam_parts(beam)
    % Preserve the beam vector order when its argument is measured.
    if isstruct(beam)
        if ~isscalar(beam) || ~isfield(beam, 'value') || ~isfield(beam, 'std_dev')
            error('ricemath:beams:argument', 'expected scalar measured beam struct');
        end
        value = beam.value;
        deviations = beam.std_dev;
    else
        value = beam;
        deviations = zeros(size(value));
    end
    if ~isnumeric(value) || ~isreal(value) || numel(value) ~= 5 || ...
            ~isequal(size(value), size(deviations)) || deviations(1) ~= 0
        error('ricemath:beams:argument', 'beam needs five values and deviations; kind is exact');
    end
    kind = double(value(1));
    if ~isfinite(kind) || kind < 0 || kind > 16 || fix(kind) ~= kind
        error('ricemath:beams:argument', 'invalid beam kind');
    end
    counts = [3 2 4 2 3 3 3 2 2 4 2 3 2 3 2 3 3];
    indices = 2:counts(kind + 1) + 1;
    constructor = arrayfun(@(v, u) struct('value', v, 'std_dev', u), ...
                           value(indices), deviations(indices), 'UniformOutput', false);
    constructor = reshape(constructor, 1, []);
end

function [names, seam] = warning_names(name, kind, values, deviations)
    % Name the branch quantity when the C note marks a seam.
    seam = '';
    if strncmp(name, 'influence_', 10)
        names = {'span', 'section', 'load_x', 'e', 'i'};
        [names, seam] = influence_names(values, deviations);
        return
    end
    names = {'span', 'w'};
    if kind >= 6 && kind <= 10
        names{1} = 'length';
    end
    if any(kind == [0 6])
        names = [names(1), {'a', 'p'}];
        if strcmp(name, 'at') && ...
                near_seam(values(4) - values(2), hypot(deviations(4), deviations(2)))
            seam = 'x - a';
        elseif kind == 0 && strcmp(name, 'extremes') && ...
                near_seam(values(1) - 2 * values(2), hypot(deviations(1), 2 * deviations(2)))
            seam = 'span - 2 a';
        end
    end
    if kind == 5
        names = {'span', 'ma', 'mb'};
    elseif kind == 8
        names{2} = 'm';
    end
    if strcmp(name, 'at')
        names = [names, {'x', 'e', 'i'}];
    elseif strcmp(name, 'extremes')
        names = [names, {'e', 'i'}];
    end
end

function [names, seam] = influence_names(values, deviations)
    % The branch of an influence line is selected by load_x minus section.
    names = {'span', 'section', 'load_x', 'e', 'i'};
    seam = '';
    if numel(values) == 2
        names = {'span', 'load_x'};
    elseif near_seam(values(3) - values(2), hypot(deviations(2), deviations(3)))
        seam = 'load_x - section';
    end
end

function result = near_seam(gap, sigma)
    % An exact branch quantity cannot cross a seam due to uncertainty.
    result = sigma > 0 && abs(gap) <= 2 * sigma;
end
